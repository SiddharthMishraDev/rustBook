struct User {
    active: bool,
    username: String,
    email: String,
    sign_in_count: u64,
}

struct Color(i32, i32, i32);
struct AlwaysEqual;

#[derive(Debug)]
struct Rectangle {
    width: u32,
    height: u32,
}

impl Rectangle {
    fn area(&self) -> u32 {
        self.width * self.height
    }
    fn width(&self) -> bool {
        self.width > 0
    }
}
fn main() {
    let mut user = User {
        active: true,
        username: String::from("username123"),
        email: String::from("username123@example.com"),
        sign_in_count: 45,
    };
    user.email = String::from("username1234@example.com");
    let mut _user2 = User {
        email: String::from("another@example.com"),
        ..user
    };
    let rect1 = Rectangle {
        width: 32,
        height: 32,
    };
    println!("rect1 is {rect1:?}");
    println!("rect1 area:{}", rect1.area());
}

fn build_user(username: String, email: String) -> User {
    User {
        active: true,
        username,
        email,
        sign_in_count: 1,
    }
}
