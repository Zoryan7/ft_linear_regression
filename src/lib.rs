use std::fs::File;
use std::io::{BufRead, BufReader};

pub fn load_theta() -> (f64, f64) 
{
    match File::open("theta.txt") 
    {
        Ok(file) => 
        {
            let mut reader = BufReader::new(file);
            let mut bias = String::new();
            let mut weight = String::new();
            
            reader.read_line(&mut bias).expect("impossible to read bias line");
            reader.read_line(&mut weight).expect("impossible to read weight line");

            (bias.trim().parse::<f64>().expect("Failed to convert Bias in numeric value"), 
            weight.trim().parse::<f64>().expect("Failed to convert Bias in numeric value"))
        }
        Err(_file) => 
        {
            eprintln!("theta file not found, the values are automaticly set at 0");
            (0.0, 0.0)
        }
    }
}

pub fn load_data() -> Vec<(f64, f64)>
{
    let file = File::open("data.csv").expect("cannot open data.csv");
    let reader = BufReader::new(file);
    let mut data : Vec<(f64, f64)> = Vec::new();

    for line in reader.lines().skip(1)
    {
        let line = line.expect("cannot read the line");
        let (mil, price) : (&str, &str) = line.split_once(",").expect("data syntax error");
        let mil = mil.trim().parse::<f64>().expect("cannot convert data");
        let price = price.trim().parse::<f64>().expect("cannot convert data");
        
        data.push((mil, price));
    }
    assert!(!data.is_empty(), "data set is empty");
    data
}