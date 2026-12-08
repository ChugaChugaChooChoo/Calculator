use std::io;

fn main() {
    let mut x: String = String::new();
    let mut y: String = String::new();
    let result: i32;
    let mut op: String = String::new();

    println!("Enter the first number: ");
    io::stdin().read_line(&mut x).expect("Invalid input");
    let x: i32 = match x.trim().parse() {
        Ok(num) => num,
        Err(_) => {
            println!("Invalid input");
            return;
        }
    };

    println!("Enter the second number: ");
    io::stdin().read_line(&mut y).expect("Invalid input");
    let y: i32 = match y.trim().parse() {
        Ok(num) => num,
        Err(_) => {
            println!("Invalid input");
            return;
        }
    };

    println!("List of operators:");
    println!("(1) Addition");
    println!("(2) Subtraction");
    println!("(3) Multiplication");
    println!("(4) Division");
    println!("Select the number associated with the desired operation");

    io::stdin().read_line(&mut op).expect("Invalid input");
    let op: i32 = match op.trim().parse() {
        Ok(num) => num,
        Err(_) => {
            println!("Invalid input");
            return;
        }
    };

    result = match op {
        1 => x + y,
        2 => x - y,
        3 => x * y,
        4 => {
            if y == 0 {
                println!("Cannot divide by zero");
                return;
            }
            x / y
        }
        _ => {
            println!("Invalid operator");
            return;
        }
    };

    println!("Result: {}", result);

}
