use std::{collections::{HashMap, HashSet}, fs::File, io::{BufRead, BufReader}};

use num_bigint::BigInt;

fn main() -> std::io::Result<()> {
  let file = File::open("src/input.txt")?;
  let reader = BufReader::new(file);
  let mut adj_arr: HashMap<i64, HashSet<i64>> = HashMap::new();
  let mut deg_sum: HashMap<i64, (BigInt, BigInt)> = HashMap::new();
  let mut deg: HashMap<i64, i64> = HashMap::new();

  for line in reader.lines() {
    let line = line?;
    let line_str = line.trim();
    let words: Vec<&str> = line_str.split("-").collect();
    let first = words[0].parse::<i64>().unwrap();

    for entry in words[1].split(",") {
      let number_entry = entry.parse::<i64>().unwrap();
      adj_arr.entry(first).or_insert(HashSet::new()).insert(number_entry);
      adj_arr.entry(number_entry).or_insert(HashSet::new()).insert(first);
    }
  }

  // println!("{:?}", adj_arr);
  let n = adj_arr.keys().count() as i64;
  let mut starting_point = 0;

  for entry in adj_arr.keys() {
    let entry_deg = adj_arr.get(entry).unwrap().iter().count();
    deg_sum.entry(*entry).or_insert((BigInt::from(entry_deg), BigInt::from(0)));
    deg.entry(*entry).or_insert(entry_deg as i64);
    if entry_deg == 2 {
      starting_point = *entry;
    }

  }
  
  // println!("Initial deg_sum: {:?}", deg_sum);

  // Initial Part 1

  for _ in 0..=n/2+1 {
    for light_number in adj_arr.keys() {
      let (old_light, _) = deg_sum.entry(*light_number).or_default().clone();

      for vertex in adj_arr.get(light_number).unwrap() {
        let (_, new_v) = deg_sum.entry(*vertex).or_default();
        *new_v += &old_light;
      }
    }

    for entry in adj_arr.keys() {
      let (old, new) = deg_sum.entry(*entry).or_default();
      *old += new.clone();
      *new = BigInt::from(0);
    }
    // println!("{:?}", deg_sum);
  }

  let mut middle = 0;
  let mut highest = BigInt::from(0);
  for (light, (a, _)) in &deg_sum {
    let a_clone = a.clone();
    if a_clone > highest {
      highest = a_clone;
      middle = *light;
    }
  }

  println!("{}", middle);
  // println!("Final deg_sum: {:?}", deg_sum);

  // Part 2

  // Build outer ring

  let mut matrix_grid: Vec<Vec<i64>> = Vec::new();
  let mut passed: HashSet<i64> = HashSet::new();
  let length = (n as f64).sqrt() as i64;

  for i in 0..length {
    for j in 0..length {
      let inner_vec =  matrix_grid.get_mut(i as usize);
      match inner_vec {
        None => {
          matrix_grid.push(vec![0]);
        }
        Some(vec) => {
          vec.push(0);
        }
      }
    }
  }

  matrix_grid[0][0] = starting_point;
  passed.insert(starting_point);
  let mut k = 0;
  let mut i = 0;
  let mut j = 1;

  loop {
    for set_entry in adj_arr.get(&starting_point).unwrap() {
      let deg = deg.get(set_entry).unwrap();
      let contained = passed.contains(set_entry);

      if *deg == 3 && !contained {
        matrix_grid[i][j] = *set_entry;
        passed.insert(*set_entry);
        starting_point = *set_entry;
        break;
      }
      else if *deg == 2 && !contained {
        matrix_grid[i][j] = *set_entry;
        passed.insert(*set_entry);
        starting_point = *set_entry;
        k += 1;
      }
    }
    if k == 0 {
      j += 1;
    }
    else if k == 1 {
      i += 1;
    }
    else if k == 2 {
      j -= 1;
    }
    else {
      i -= 1;
    }
    if i == 0 && j == 0 {
      break;
    }
  }

  for i in 1..length-1 {
    for j in 0..length-2 {
      for entry in adj_arr.get(&matrix_grid[i as usize][j as usize]).unwrap() {
        if adj_arr.get(&matrix_grid[(i-1) as usize][(j+1) as usize]).unwrap().contains(entry) && !passed.contains(entry) {
          matrix_grid[i as usize][(j+1) as usize] = *entry;
          passed.insert(*entry);
        }
      }
    }
  }

  /* for vec in &matrix_grid {
    println!("{:?}", vec);
  } */
  let matrix_clone = matrix_grid.clone();

  let coords = find_coordinate(matrix_clone, (1, (47,30)), (2, (29,59)), (3, (56,35)), 2026);

  println!("Coords: {:?}", coords);

  Ok(())
}

fn find_coordinate(
  matrix: Vec<Vec<i64>>, 
  (id_1, coord_1): (i64, (i64, i64)), 
  (id_2, coord_2): (i64, (i64, i64)), 
  (id_3, coord_3): (i64, (i64, i64)), 
  searched_id: i64
) -> (i64, i64) {
  let options = ["rotate", "rotate", "rotate", "flip"];

  for option_1 in options {
    for option_2 in options {
      for option_3 in options {
        for option_4 in options {
        }
      }
    }
  }
  let mut matrix_coord_1 = (0, 0);
  let mut matrix_coord_2 = (0, 0);
  let mut matrix_coord_3 = (0, 0);
  let mut matrix_coord_searched = (0, 0);
  for i in 0..matrix.len() {
    for j in 0..matrix.len() {
      if matrix[i][j] == id_1 {
        matrix_coord_1 = (i as i64, j as i64);
      }
      else if matrix[i][j] == id_2 {
        matrix_coord_2 = (i as i64, j as i64);
      }
      else if matrix[i][j] == id_3 {
        matrix_coord_3 = (i as i64, j as i64);
      }
      else if matrix[i][j] == searched_id {
        matrix_coord_searched = (i as i64, j as i64);
      }
    }
  }

  let matrix_diff_1_2: (i64, i64) = (matrix_coord_2.0 - matrix_coord_1.0, matrix_coord_2.1 - matrix_coord_1.1);
  // let matrix_diff_1_3 = (matrix_coord_3.0 - matrix_coord_1.0, matrix_coord_3.1 - matrix_coord_1.1);
  let matrix_diff_1_searched = (matrix_coord_searched.0 - matrix_coord_1.0, matrix_coord_searched.1 - matrix_coord_1.1);

  let org_diff_1_2: (i64, i64) = (coord_1.0 - coord_2.0, coord_1.1 - coord_2.1);
  // let org_diff_1_3: (i64, i64) = (coord_1.0 - coord_3.0, coord_1.1 - coord_3.1);
  
  println!("matrix_diff_1_2: {:?}", matrix_diff_1_2);
  println!("matrix_diff_1_searched: {:?}", matrix_diff_1_searched);
  println!("org_diff_1_2: {:?}", org_diff_1_2);

  if matrix_diff_1_2.0 == org_diff_1_2.0 && matrix_diff_1_2.1 == org_diff_1_2.1 {
    return (-matrix_diff_1_searched.0 + coord_1.0, -matrix_diff_1_searched.1 + coord_1.1);
  }
  if matrix_diff_1_2.0 == -org_diff_1_2.0 && matrix_diff_1_2.1 == -org_diff_1_2.1 {
    return (matrix_diff_1_searched.0 + coord_1.0, matrix_diff_1_searched.1 + coord_1.1);
  }
  if matrix_diff_1_2.0 == org_diff_1_2.0 && matrix_diff_1_2.1 == -org_diff_1_2.1 {
    return (-matrix_diff_1_searched.0 + coord_1.0, matrix_diff_1_searched.1 + coord_1.1);
  }
  if matrix_diff_1_2.0 == -org_diff_1_2.0 && matrix_diff_1_2.1 == org_diff_1_2.1 {
    return (matrix_diff_1_searched.0 + coord_1.0, -matrix_diff_1_searched.1 + coord_1.1);
  }
  if matrix_diff_1_2.0 == org_diff_1_2.1 && matrix_diff_1_2.1 == org_diff_1_2.0 {
    return (-matrix_diff_1_searched.1 + coord_1.0, -matrix_diff_1_searched.0 + coord_1.1);
  }
  if matrix_diff_1_2.0 == -org_diff_1_2.1 && matrix_diff_1_2.1 == -org_diff_1_2.0 {
    return (matrix_diff_1_searched.1 + coord_1.0, matrix_diff_1_searched.0 + coord_1.1);
  }
  if matrix_diff_1_2.0 == org_diff_1_2.1 && matrix_diff_1_2.1 == -org_diff_1_2.0 {
    return (matrix_diff_1_searched.1 + coord_1.0, -matrix_diff_1_searched.0 + coord_1.1);
  }
  if matrix_diff_1_2.0 == -org_diff_1_2.1 && matrix_diff_1_2.1 == org_diff_1_2.0 {
    return (-matrix_diff_1_searched.1 + coord_1.0, matrix_diff_1_searched.0 + coord_1.1);
  }


  (0, 0)
}