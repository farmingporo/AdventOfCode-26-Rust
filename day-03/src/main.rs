use std::{collections::HashMap, fs::File, io::{BufRead, BufReader, ErrorKind::NetworkDown}};

fn main() -> std::io::Result<()> {
    let file = File::open("src/input.txt")?;
    let reader = BufReader::new(file);
    let mut matrix: Vec<Vec<char>> = Vec::new();
    let mut k = 0;

    for line in reader.lines() {
      let line = line?;
      matrix.push(line.trim().chars().collect());
      k += 1;
    }

    let n = matrix.len();
    let mut sum = 0;

    // PART 1

    for i in 0..n {
      for j in 0..n {
        if matrix[i][j] == '#' {
          for k in 1..n {
            if i+k < n && j+k < n {
              if matrix[i+k][j] == '#' && matrix[i][j+k] == '#' && matrix[i+k][j+k] == '#' {
                sum += 1;
              }
            }
          }
        }
      }
    }

    println!("{}", sum);

    // PART 2

    for i in 0..n {
      for j in 0..n {
        if matrix[i][j] == '#' {
          for k in 1..j+1 {
            for l in 1..n-j {
              if i+k+l < n {
                if matrix[i+k+l][j-k+l] == '#' && matrix[i+k][j+l] == '#' && matrix[i+l][j-k] == '#' {
                  sum += 1;
                }
              }
            }
          }
        }
      }
    }

    println!("{}", sum);

    Ok(())
}
