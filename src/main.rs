// TODO: Implement objective function

// Simple objective function, do the parameters sum to 10?
fn obj(params: Vec<f64>) -> f64{
    let mut sum = 0.0;
    let wanted_total = 10.0;
    for item in &params{
        sum += item;
    }
    // Use sum of squares
    let diff = sum - wanted_total;
    diff * diff
}


fn init(pop_size: usize, num_params: usize) -> Vec<f64>{
    // Initialize population as 2d array
    let mut population = vec![0.0; pop_size * num_params];
    for item in &mut population {
        *item = rand::random();
    }
    population
}

// TODO: Implement evaluation

// TODO: Implement selection

// TODO: Implement crossover

// TODO: Implement mutation

fn main() {
    let population = init(5, 6);
    println!("Length of parameters vector: {}", population.len());
    let fitness = obj(population);
    println!("Fitness: {}", fitness)
}
