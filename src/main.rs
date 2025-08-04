use key_sort::sort::Sorter;
use key_sort::sort::key_sort::KeySort;
use key_sort::sort::std_sort_unstable::StdSort;
use key_sort::util::{read_numbers, write_random_numbers};
use rand::distr::Uniform;
use std::fs::OpenOptions;
use std::io::Write;
use std::path::Path;

fn run_test(file_path: &str, size: usize, amplitude: i32) -> (f64, f64) {
    // Gera arquivo se não existir
    if !Path::new(file_path).exists() {
        println!(
            "Gerando arquivo {} (size: {}, amplitude: {})...",
            file_path, size, amplitude
        );
        write_random_numbers(file_path, size, Uniform::new(0, amplitude).unwrap());
    }

    let values: Vec<i32> = read_numbers(file_path);

    // Testa StdSort
    let data_std = values.clone();
    let start = std::time::Instant::now();
    Sorter::<StdSort>::sort(data_std);
    let elapsed_std = start.elapsed().as_secs_f64();

    // Testa KeySort
    let data_key = values.clone();
    let start = std::time::Instant::now();
    Sorter::<KeySort>::sort(data_key);
    let elapsed_key = start.elapsed().as_secs_f64();

    (elapsed_std, elapsed_key)
}

fn main() -> std::io::Result<()> {
    // Parâmetros de teste: (tamanho, amplitude)
    let test_cases = [
        (1_000_000, 10_000),
        (1_000_000, 100_000),
        (10_000_000, 10_000),
        (10_000_000, 100_000),
        (50_000_000, 10_000),
        (50_000_000, 100_000),
        (100_000_000, 10_000),
        (100_000_000, 100_000),
    ];

    // Arquivo CSV para salvar resultados
    let mut file = OpenOptions::new()
        .create(true)
        .append(true)
        .open("benchmark_results.csv")?;

    // Escreve cabeçalho (apenas uma vez)
    writeln!(file, "size,amplitude,factor,stdsort_sec,keysort_sec")?;

    for &(size, amplitude) in &test_cases {
        let factor = size as f64 / amplitude as f64;
        let file_path = format!("res/test_{}_{}.bin", size, amplitude);
        let (std_time, key_time) = run_test(&file_path, size, amplitude);

        println!(
            "Test size: {}, amplitude: {}, factor: {:.2} -> StdSort: {:.3}s, KeySort: {:.3}s",
            size, amplitude, factor, std_time, key_time
        );

        writeln!(
            file,
            "{},{},{:.2},{:.6},{:.6}",
            size, amplitude, factor, std_time, key_time
        )?;
    }

    println!("Testes concluídos. Resultados em benchmark_results.csv");

    Ok(())
}
