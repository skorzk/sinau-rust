use std::io;

pub fn login() {
    let mut username = String::new();
    let mut password = String::new();

    println!("Masukkan username: ");
    io::stdin().read_line(&mut username).unwrap();
    println!("Masukkan password: ");
    io::stdin().read_line(&mut password).unwrap();

    if username.trim() == "user" && password.trim() == "123" {
        println!("Login berhasil")
    } else {
        if username.trim() != "user" {
            println!("Username salah!");
        }
        if password.trim() != "123" {
            println!("password salah!")
        }
    }
}
