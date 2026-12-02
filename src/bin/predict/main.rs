use std::io::{self, Write};
use std::print;
use ft_linear_regression::load_theta;

fn main()
{
    let (bias, weight): (f64, f64) = load_theta();
    
    print!("Enter the milleage: ");
    io::stdout().flush().expect("impossible to write the prompt");
    
    let mut input = String::new();
      io::stdin().read_line(&mut input).expect("impossible to read the standard input");
    let milleage = input.trim().parse::<f64>().expect("Failed to convert Milleage in numeric value");
    
    let price = (milleage * weight) + bias;
    println!("The estimated price for that milleage is {:.2}", price);
}