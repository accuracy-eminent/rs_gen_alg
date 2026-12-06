// TODO: Implement GE for objective function

// TODO: Implement initialization

fn init(pop_size: usize, num_params: usize) -> Vec<f64>{
    // Initialize population as 2d array
    let population = vec![0.0; pop_size * num_params];
    population
}

// TODO: Implement evaluation

// TODO: Implement selection

// TODO: Implement crossover

// TODO: Implement mutation

fn main() {
    let population = init(5, 6);
    println!("Length of parameters vector: {}", population.len());
}
