use itertools::Itertools;

pub fn day01() {
    let input = include_str!("input.txt");
    let ids: Vec<i32> = input
        .lines()
        .map(|line| line.parse::<i32>().expect("Failed to parse line"))
        .collect();
    
    let mut id_counts: Vec<(i32, usize)> = ids.into_iter().counts().into_iter().collect();
    id_counts.sort_unstable_by_key(|&(id, count)| (std::cmp::Reverse(count), id));

    let most_common_product: i32 = id_counts
        .iter()
        .take(3)
        .map(|&(id, _)| id)
        .product();
    
    let least_common_product: i32 = id_counts
        .iter()
        .rev()
        .take(3)
        .map(|&(id, _)| id)
        .product();

    println!("Part 1: {}", most_common_product);
    println!("Part 2: {}", least_common_product);
}