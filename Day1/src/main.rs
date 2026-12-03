use std::fs;
use std::collections::HashMap;

fn main() 
{
    let file_path  = "./data/input.txt";
    let contents = read_file(file_path);
    let stuff = parse_file_content(contents);

    print_three_most_frequent_items(stuff.clone());
    print_three_least_frequent_items(stuff.clone());
}

fn print_three_most_frequent_items(mut stuff: HashMap<u32, usize>) 
{    
    let first = stuff.clone().into_iter().max_by_key(|(_, count)| *count).map_or_default(|(value, _)| value);
    println!("{:?}", first);
    stuff.remove(&first);
    
    let second = stuff.clone().into_iter().max_by_key(|(_, count)| *count).map_or_default(|(value, _)| value);
    println!("{:?}", second);
    stuff.remove(&second);
    
    let third = stuff.clone().into_iter().max_by_key(|(_, count)| *count).map_or_default(|(value, _)| value);
    println!("{:?}", third);
    stuff.remove(&third);
    
    let result: u64 = (first as u64) * (second as u64) * (third as u64);
    
    println!("result: {:?}", &result);
}

fn print_three_least_frequent_items(mut stuff: HashMap<u32, usize>) 
{    
    let first = stuff.clone().into_iter().min_by_key(|(_, count)| *count).map_or_default(|(value, _)| value);
    println!("{:?}", first);
    stuff.remove(&first);
    
    let second = stuff.clone().into_iter().min_by_key(|(_, count)| *count).map_or_default(|(value, _)| value);
    println!("{:?}", second);
    stuff.remove(&second);
    
    let third = stuff.clone().into_iter().min_by_key(|(_, count)| *count).map_or_default(|(value, _)| value);
    println!("{:?}", third);
    stuff.remove(&third);
    
    let result: u64 = (first as u64) * (second as u64) * (third as u64);
    
    println!("result: {:?}", &result);
}

fn read_file(file_path: &str) -> String 
{
    let contents = fs::read_to_string(file_path)
                .expect("Should have been able to read the file");

    return contents;
}

fn parse_file_content(contents: String) -> HashMap<u32, usize>
{
    // Parse file content to HashMap
    let mut collection: Vec<u32> = contents
                                .split("\n")
                                .map(|x| 
                                    x.parse::<u32>().unwrap())
                                .collect();

    collection.sort();

    let mut stuff: HashMap<u32, usize> = HashMap::new();

    for value in collection 
    {
        *stuff.entry(value).or_default() += 1;
    };

    return stuff;
}
