struct Solution;

impl Solution {
    fn odd_pattern(s: String, i: usize) -> (usize, usize) {
        let s_bytes = s.as_bytes();
        let n = s.len();
        let (mut left, mut right) = (i as isize, i as isize);

        while left >= 0 && right < n as isize && s_bytes[left as usize] == s_bytes[right as usize] {
            left -= 1;
            right += 1;
        }
        ((left + 1) as usize, right as usize)
    }
    fn even_pattern(s: String, i: usize, j: usize) -> (usize, usize) {
        let s_bytes = s.as_bytes();
        let n = s.len();
        let (mut left, mut right) = (i as isize, j as isize);

        while left >= 0 && right < n as isize && s_bytes[left as usize] == s_bytes[right as usize] {
            left -= 1;
            right += 1;
        }
        ((left + 1) as usize, right as usize)
    }
    pub fn longest_palindrome(s: String) -> String {
        let n = s.len();
        let mut start = 0;
        let mut max_len = 1;

        for i in 0..n {
            let (l1, r1) = Self::odd_pattern(s.clone(), i);
            if r1 - l1 > max_len {
                start = l1;
                max_len = r1 - l1;
            }

            if i + 1 < n {
                let (l2, r2) = Self::even_pattern(s.clone(), i, i + 1);
                if r2 - l2 > max_len {
                    start = l2;
                    max_len = r2 - l2;
                }
            }
        }

        s[start..start + max_len].to_string()
    }
}

fn main() {
    let ans = Solution::longest_palindrome("babad".to_string());
    println!("{}", ans);
}
