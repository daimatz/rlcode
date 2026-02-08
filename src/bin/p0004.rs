struct Solution;

impl Solution {
    pub fn find_median_sorted_arrays(nums1: Vec<i32>, nums2: Vec<i32>) -> f64 {
        let mut merged = Vec::with_capacity(nums1.len() + nums2.len());
        merged.extend_from_slice(&nums1);
        merged.extend_from_slice(&nums2);
        merged.sort_unstable();
        let n = merged.len();
        if n % 2 == 1 {
            merged[n / 2] as f64
        } else {
            (merged[n / 2 - 1] as f64 + merged[n / 2] as f64) / 2.0
        }
    }
}

fn main() {
    let ans = Solution::find_median_sorted_arrays(vec![1,2,3,4,5], vec![6,7,8,9,10,11,12,13,14,15,16,17]);
    println!("{}", ans);
}
