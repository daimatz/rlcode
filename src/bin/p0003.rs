struct Solution;

impl Solution {
    pub fn length_of_longest_substring(s: String) -> i32 {
        let mut seen = [false; 128];
        let (mut left, mut right) = (0, 0);
        let mut ans = 0;
        let s_bytes = s.as_bytes();

        while right < s.len() {
            let r = s_bytes[right] as usize;
            if !seen[r] {
                seen[r] = true;
                right += 1;
                ans = ans.max(right - left);
            } else {
                let l = s_bytes[left] as usize;
                seen[l] = false;
                left += 1;
            }
        }

        ans as i32
    }
}

fn main() {
    let ans = Solution::length_of_longest_substring("abcabcbb".to_string());
    println!("{}", ans);
}
