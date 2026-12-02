use std::{collections::HashMap, fs::{File}, io::{BufRead, BufReader}};

fn main() -> std::io::Result<()> {
    let file = File::open("src/input.txt")?;
    let reader = BufReader::new(file);

    let mut numbers: HashMap<String, i64> = HashMap::new();

    for line in reader.lines() {
      let line = line?;
      let key = line.trim();
      *numbers.entry(key.to_string()).or_insert(0) += 1;
    }

    let mut first: &String = &String::new();
    let mut second: &String = &String::new();
    let mut third: &String = &String::new();

    // PART 1

    for key in numbers.keys() {
      let current = *numbers.get(key).expect("No number for this key");
      if numbers.get(first).is_none() || current > *numbers.get(first).expect("No value for first") {
        if numbers.get(second).is_none() || current > *numbers.get(second).expect("No value for second") {
          if numbers.get(third).is_none() || current > *numbers.get(third).expect("No value for third") {
            first = second;
            second = third;
            third = key;
          }
          else {
              first = second;
              second = key;
          }
        }
        else {
            first = key;
        }
      }
    }
    
    println!("Part 1: {}", (*first).parse::<i64>().unwrap()*(*second).parse::<i64>().unwrap()*(*third).parse::<i64>().unwrap());

    // PART 2

    for key in numbers.keys() {
      let current = *numbers.get(key).expect("No number for this key");
      if current < *numbers.get(first).expect("No value for first") {
        if current < *numbers.get(second).expect("No value for second") {
          if current < *numbers.get(third).expect("No value for third") {
            first = second;
            second = third;
            third = key;
          }
          else {
              first = second;
              second = key;
          }
        }
        else {
            first = key;
        }
      }
    }
    
    println!("Part 2: {}", (*first).parse::<i64>().unwrap()*(*second).parse::<i64>().unwrap()*(*third).parse::<i64>().unwrap());

    Ok(())
}
