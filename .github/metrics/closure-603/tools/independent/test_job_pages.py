import hashlib
import json
import unittest
from job_pages import validate, Hold


def job(n, attempt=1, run=42):
    return dict(id=n, run_attempt=attempt, run_id=run)


def page(total, *jobs):
    return json.dumps(dict(total_count=total, jobs=jobs)).encode()


def check(pages, digests=None, size=2):
    if digests is None:
        digests = {n: hashlib.sha256(raw).hexdigest() for n, raw in pages.items()}
    return validate(42, size, pages, digests)


class PageTests(unittest.TestCase):
    def test_complete(self):
        r = check({1: page(3, job(1), job(2)), 2: page(3, job(3))})
        self.assertEqual(r['jobs'], 3)
        self.assertEqual(r['qualification'], 'NOT_ASSESSED')

    def test_zero_explicit(self):
        self.assertEqual(check({1: page(0)})['jobs'], 0)

    def test_attempt_reuse(self):
        self.assertEqual(check({1: page(2, job(1), job(1, 2))})['jobs'], 2)

    def test_truncated(self):
        with self.assertRaises(Hold):
            check({1: page(3, job(1), job(2))})

    def test_early_empty(self):
        with self.assertRaises(Hold):
            check({1: page(3), 2: page(3, job(3))})

    def test_drift(self):
        with self.assertRaises(Hold):
            check({1: page(3, job(1), job(2)), 2: page(4, job(3), job(4))})

    def test_duplicate(self):
        with self.assertRaises(Hold):
            check({1: page(3, job(1), job(2)), 2: page(3, job(1))})

    def test_foreign(self):
        with self.assertRaises(Hold):
            check({1: page(1, job(1, run=43))})

    def test_gap_extra_empty(self):
        for pages in ({2: page(0)}, {1: page(0), 2: page(0)}, {}):
            with self.subTest(pages=pages), self.assertRaises(Hold):
                check(pages)

    def test_digest(self):
        for digests in ({1: '0'*64}, {}, {1: '0'*64, 2: '0'*64}):
            with self.subTest(digests=digests), self.assertRaises(Hold):
                check({1: page(0)}, digests)

    def test_invalid_identity(self):
        for row in (job(True), job(1, 0), job(1, run=True), {}):
            with self.subTest(row=row), self.assertRaises(Hold):
                check({1: page(1, row)})

    def test_invalid_count_and_json(self):
        for raw in (page(True), page(-1), b'{}', b'not json', b'[]',
                    b'{"total_count":0,"total_count":0,"jobs":[]}'):
            with self.subTest(raw=raw), self.assertRaises(Hold):
                check({1: raw})

    def test_oversized_or_short(self):
        for raw in (page(1, job(1), job(2)), page(2, job(1))):
            with self.subTest(raw=raw), self.assertRaises(Hold):
                check({1: raw})

    def test_invalid_page_size(self):
        for size in (0, True, 101):
            with self.subTest(size=size), self.assertRaises(Hold):
                check({1: page(0)}, size=size)
