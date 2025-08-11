extern crate rocket;

use lightning_parser::build_rocket;

#[rocket::launch]
fn rocket() -> _ {
    build_rocket()
}
