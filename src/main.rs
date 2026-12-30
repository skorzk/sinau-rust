use register::register;

mod login;
mod register;
mod sapa;

fn main() {
    login::login();
    let (username, password) = register();
    println!("{}{}", username, password);
    sapa::sapa();
}
