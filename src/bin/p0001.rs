use std::collections::HashMap;

struct Solution;

impl Solution {
    pub fn two_sum(nums: Vec<i32>, target:i32) -> Vec<i32> {
        let mut map: HashMap<i32, usize> = HashMap::new();

        for (i, &x) in nums.iter().enumerate() {
            let need = target - x;
            if let Some(&j) = map.get(&need) {
                return vec![j as i32, i as i32];
            }

            map.insert(x, i);
        }

        unreachable!()
    }
}

fn main() {
    let ans = Solution::two_sum(vec![2, 7, 11, 15], 9);
    println!("{:?}", ans);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sample1() {
        assert_eq!(Sollution::two_sum(vec![2, 7, 11, 15], 9), vec![0, 1]);
    }
}
