use std::io;

pub fn sapa() {
    let mut name = String::new();

    println!("Masukkan nama anda: ");
    io::stdin().read_line(&mut name).unwrap();

    println!("Hi {}, Selamat datang di rust!", name.trim());
}
