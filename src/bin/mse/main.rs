use ft_linear_regression::{load_data, load_theta};

fn mean_squad_error(errors : Vec<f64>) -> f64
{
    let mut sum = errors[0] * errors[0];
    for i in errors.iter().skip(1)
    {
        sum += i * i;
    }
    let sum = sum / errors.len() as f64;
    sum
}

fn mean_absolute_percentage_error()
{
    
}

fn main()
{
    let (bias, weight): (f64, f64) = load_theta();
    let data : Vec<(f64, f64)> = load_data();
    let mut errors : Vec<f64> = Vec::new();
    for &(mileage, real_price) in &data
    {
        let predict = bias + (weight * mileage);
        errors.push(predict - real_price);
    }
    let mse : f64 = mean_squad_error(errors);
    let mut total_error = 0.0;
    for &(mileage, real_price) in &data 
    {
        let prediction = bias + weight * mileage;
        let error = ((prediction - real_price) / real_price).abs();
        total_error += error;
    }
    let mape = total_error / data.len() as f64 * 100.0;
    println!("MAPE : {:.2} %", mape);
    println!("MSE : {:.2}", mse);
}