use ft_linear_regression::{load_data, load_theta};
use plotters::prelude::*;

fn main()
{
    let root = BitMapBackend::new("graph.png", (1600, 1200)).into_drawing_area();
    let data = load_data();
    let (bias, weight) = load_theta();
    root.fill(&WHITE).expect("impossible to fill the graph background");
    let mut chart = ChartBuilder::on(&root).margin(20).caption("Linear Regression", ("sans-serif", 40).into_font())
    .x_label_area_size(40).y_label_area_size(60).build_cartesian_2d(0.0..250000.0, 0.0..10000.0)
    .expect("impossible to build the graph");
    
    chart.configure_mesh()
    .x_desc("Mileage(km)").y_desc("Price")
    .draw()
    .expect("impossible to draw the graph"); //axes

    chart.draw_series(
    data.iter().map(|&(km, price)| 
    {
    	Circle::new((km, price), 5, BLUE.filled())
    })).expect("impossible to draw point data"); // point

    let begin_price = bias + (weight * 0.0);
    let end_price = bias + (weight * 250000.0);
    chart.draw_series(
    LineSeries::new(
    [(0.0, begin_price),(250000.0, end_price)], &RED));
    
    root.present().expect("impossible to save the graph image");
}