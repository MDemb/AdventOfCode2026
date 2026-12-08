use std::fs;
use std::collections::HashMap;

fn main() {
    let file_path  = "./data/input.txt";
    let orders = read_file(file_path);
    let task_one = false;

    let mut current_position: u8 = 0;

    if task_one {
        let total_distance: u32 = orders.chars()
                                        .map(|char| parse_char_to_int(char))
                                        .map(|operation| calculate_distance_and_update_current_position(&mut current_position, operation) as u32)
                                        .sum();
                                    
        println!("Total distance: {}", total_distance);
    }
    else
    {
        let operations: Vec<u8> = orders.chars()
                                            .map(|char| parse_char_to_int(char))
                                            .collect();
        
        let mut operations_hash_map = convert_to_hash_map(operations);

        let mut total_distance = 0;
        let num_values = operations_hash_map.remove(&current_position).unwrap(); // get num_values of current position
        total_distance += 6 * num_values as u32; // add distances of current position
        
        while operations_hash_map.len() > 0 {
            let keys: Vec<&u8> = operations_hash_map.keys().collect(); // get all remaining keys
            let max_distance_key = get_key_with_max_distance(&current_position, keys); // get key with max distance to current position
            total_distance += calculate_distance_and_update_current_position(&mut current_position, max_distance_key) as u32; // calculate distance between key and update current position
            let num_values = operations_hash_map.remove(&current_position).unwrap() - 1; // get num_values of current position and substract 1 for current position
            total_distance += 6 * num_values as u32; // add distances of current position
        }

        println!("Total distance maximized: {}", total_distance);
    }

}

fn get_key_with_max_distance(current_position: &u8, keys: Vec<&u8>) -> u8 {
    let keys_distances: Vec<u8> = keys.clone()
                                        .into_iter()
                                        .map(|key| calculate_distance(*current_position, *key))
                                        .collect();

    let max_distance = keys_distances.clone().into_iter().max().unwrap();
    let index = keys_distances.clone().iter().position(|key_distance| *key_distance == max_distance).unwrap();
    let max_distance_key = **keys.get(index).unwrap();
    
    return max_distance_key;
}

fn parse_char_to_int(operation: char) -> u8 {
    let mut operation_int: u8 = 0;
    match operation {
        'r' => operation_int = 0,
        'o' => operation_int = 1,
        'y' => operation_int = 2,
        'g' => operation_int = 3,
        'b' => operation_int = 4,
        'v' => operation_int = 5,
        _ => assert!(false, "Invalid input!")
    }

    return operation_int;
}

fn convert_to_hash_map(operations: Vec<u8>) -> HashMap<u8, usize> {
    
    let mut operation_hash_map: HashMap<u8, usize> = HashMap::new();

    for operation in operations 
    {
        *operation_hash_map.entry(operation).or_default() += 1;
    };

    return operation_hash_map;
}

// Todo: merge with calculate_distance function and return tuple instead
fn calculate_distance_and_update_current_position(current_position: &mut u8, operation: u8) -> u8 {
    let distance;
    
    if *current_position == operation {
        distance = 6;
    }
    else if *current_position < operation {
        distance = operation.clone() - current_position.clone();
        *current_position = operation;
    }
    else {
        distance = (operation.clone() + 6) - current_position.clone();
        *current_position = operation;
    }
    
    return distance;
}

fn calculate_distance(current_position: u8, operation: u8) -> u8 {
    let distance;
    
    if current_position == operation {
        distance = 6;
    }
    else if current_position < operation {
        distance = operation.clone() - current_position.clone();
    }
    else {
        distance = (operation.clone() + 6) - current_position.clone();
    }
    
    return distance;
}

fn read_file(file_path: &str) -> String 
{
    let contents = fs::read_to_string(file_path)
                .expect("Should have been able to read the file");

    return contents;
}

