use rand::distr::{Distribution, Uniform};
use rand::rng;
use std::fs::File;
use std::io::{Read, Write};
use std::path::Path;

pub fn write_random_numbers<T: bytemuck::Pod + Copy + rand::distr::uniform::SampleUniform>(
    path: impl AsRef<Path>,
    count: usize,
    uniform: Uniform<T>,
) {
    let mut rng = rng();
    let values: Vec<T> = (0..count).map(|_| uniform.sample(&mut rng)).collect();

    let bytes = bytemuck::cast_slice(&values);
    let mut file = File::create(path).expect("Unable to create file");
    file.write_all(bytes).expect("Unable to write data");
}

pub fn read_numbers<T: bytemuck::Pod>(path: impl AsRef<Path>) -> Vec<T> {
    let mut file = File::open(path).expect("Unable to open file");
    let mut buffer = Vec::new();
    file.read_to_end(&mut buffer).expect("Unable to read file");

    assert!(
        buffer.len() % std::mem::size_of::<T>() == 0,
        "File size is not aligned with type size"
    );

    bytemuck::cast_slice(&buffer).to_vec()
}
