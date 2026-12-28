use sora::{interpret, Session};
use std::io::{self, Write};

fn main() {
    let mut session = Session::default();

    loop {
        print!("sora> ");
        io::stdout().flush().unwrap();

        let mut input = String::new();
        let bytes_read = io::stdin().read_line(&mut input).unwrap();

        if bytes_read == 0 {
            break;
        }

        let val = interpret(&mut session, &input);
        match val {
            Ok(Some(value)) => println!("{}", value),
            Ok(None) => (),
            Err(error) => println!("Error: {:?}", error),
        }
    }
}
