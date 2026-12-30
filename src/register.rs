use std::io;

pub fn register() -> (String, String) {
    let mut username = String::new();
    let mut password = String::new();

    println!("Masukkan username: ");
    io::stdin().read_line(&mut username).unwrap();

    println!("Masukkan password: ");
    io::stdin().read_line(&mut password).unwrap();

    //let username = &mut username.trim().to_string();
    //let password = &mut password.trim().to_string();

    (username.trim().to_string(), password.trim().to_string())
}
