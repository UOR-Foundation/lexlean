//! Prints, for each file named, the label uor-addr gives its bytes under the code-module realization
//! (`uor_addr::codemodule::address`), or `refused`.
fn main() {
    for path in std::env::args().skip(1) {
        let bytes = std::fs::read(&path).expect("a file");
        match uor_addr::codemodule::address(&bytes) {
            Ok(outcome) => println!("{}", core::str::from_utf8(outcome.address.as_ref()).unwrap_or("<label>")),
            Err(_) => println!("refused"),
        }
    }
}
