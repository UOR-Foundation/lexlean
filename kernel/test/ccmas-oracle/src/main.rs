//! Prints, for each file named, the label uor-addr gives its bytes under the code-module realization on the BLAKE3
//! axis (`uor_addr::codemodule::address_blake3`), or `refused`.
fn main() {
    for path in std::env::args().skip(1) {
        let bytes = std::fs::read(&path).expect("a file");
        match uor_addr::codemodule::address_blake3(&bytes) {
            Ok(outcome) => println!("{}", core::str::from_utf8(outcome.address.as_ref()).unwrap_or("<label>")),
            Err(_) => println!("refused"),
        }
    }
}
