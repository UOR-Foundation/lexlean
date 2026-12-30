"""Write src/Schema.lex.tex: schemas/semantic-module-v2.schema.json as one definition.

    python3 kernel/schema.py            writes the module
    python3 kernel/schema.py --check    fails when the module is not the schema as it now is

The schema is what gives each value of a semantic module its position, so the kernel carries it and a request does not.
It is carried as the text of the same JSON value without white space, in ASCII, as one string: Lean does not elaborate
an array literal of its 38,906 bytes.
"""
import json
import os
import sys

here = os.path.dirname(os.path.abspath(__file__))
schema = os.path.join(here, '..', 'schemas', 'semantic-module-v2.schema.json')
module = os.path.join(here, 'src', 'Schema.lex.tex')


def text():
    value = json.load(open(schema, encoding='utf-8'))
    compact = json.dumps(value, separators=(',', ':'), ensure_ascii=True)
    literal = compact.replace('\\', '\\\\').replace('"', '\\"')
    return ('\\begin{lexlean}{Schema}\n\\useglossary{lexlean.std.nat@1.2.0}\n\\title{Natural number addition}\n'
            '\\begin{semanticmodule}\ndefinition{\n  name: bytes,\n  parameters: [],\n  result: Bytes,\n'
            '  body: (prim utf8_encode "' + literal + '" : Bytes)\n}\n\\end{semanticmodule}\n\\end{lexlean}\n')


if __name__ == '__main__':
    if sys.argv[1:] == ['--check']:
        if open(module, 'rb').read().replace(b'\r\n', b'\n').decode() != text():
            sys.exit('kernel/src/Schema.lex.tex is not schemas/semantic-module-v2.schema.json; run kernel/schema.py')
    else:
        open(module, 'w', encoding='utf-8', newline='\n').write(text())
