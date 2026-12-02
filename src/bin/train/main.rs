use std::fs::File;
use std::io::{Write};
use ft_linear_regression::load_data;

fn gradient_descent(bias : f64,weight : f64, data : &[(f64, f64)]) -> (f64, f64)
{
    let learning_rate = 0.25;
    
    let mut bias_gradient : f64 = 0.0;
    let mut weight_gradient : f64 = 0.0;
    for &(mileage, real_price) in data
    {
        let predict = bias + (weight * mileage);
        bias_gradient += predict - real_price;
        weight_gradient += (predict - real_price) * mileage;
    }
    let count = data.len() as f64;
    (bias - learning_rate * bias_gradient / count,
    weight - learning_rate * weight_gradient / count)
}

fn print_in_file(bias: f64, weight: f64)
{
    let mut file = File::create("theta.txt").expect("cannot create theta.txt");

    writeln!(file, "{bias}").expect("cannot write bias");
    writeln!(file, "{weight}").expect("cannot write weight");
}

fn main() 
{
    let (mut bias, mut weight): (f64, f64) = (0.0, 0.0);
    let mut data : Vec<(f64, f64)> = load_data();
    let mut mileage_max :  f64 = 1.0;
    
    for &(mileage, _price) in &data
    {
        mileage_max = mileage_max.max(mileage);
    }
    for (mileage, _price) in &mut data
    {
        *mileage /= mileage_max;
    }
    for _ in 0..2000
    {
        (bias, weight) = gradient_descent(bias, weight, &data);
    }
    print_in_file(bias, weight / mileage_max);
}
