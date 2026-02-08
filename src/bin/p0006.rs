struct Solution;

impl Solution {
    pub fn convert(s: String, num_rows: i32) -> String {
        if num_rows == 1 {
            return s;
        }

        let cycle_len = 2 * num_rows - 2;
        let mut rows: Vec<String> = vec![String::new(); num_rows as usize];

        for (i, ch) in s.chars().enumerate() {
            let row = (i % (cycle_len as usize)) as i32;
            let row_index = if row < num_rows {
                row
            } else {
                cycle_len - row
            };
            rows[row_index as usize].push(ch);
        }

        rows.concat()
    }
}

fn main() {
    let ans = Solution::convert("PAYPALISHIRING".to_string(), 4);
    println!("{}", ans);
}
