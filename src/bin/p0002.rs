struct Solution;

// Definition for singly-linked list.
#[derive(PartialEq, Eq, Clone, Debug)]
pub struct ListNode {
  pub val: i32,
  pub next: Option<Box<ListNode>>
}

impl ListNode {
  #[inline]
  fn new(val: i32) -> Self {
    ListNode {
      next: None,
      val
    }
  }
}

impl Solution {
    pub fn add_two_numbers(l1: Option<Box<ListNode>>, l2: Option<Box<ListNode>>) -> Option<Box<ListNode>> {
        let mut dummy = Box::new(ListNode::new(0));
        let mut tail = &mut dummy;

        let mut p = l1;
        let mut q = l2;
        let mut carry = 0;

        while p.is_some() || q.is_some() || carry != 0 {
            let x = p.as_ref().map_or(0, |n| n.val);
            let y = q.as_ref().map_or(0, |n| n.val);

            let sum = x + y + carry;
            carry = sum / 10;

            tail.next = Some(Box::new(ListNode::new(sum % 10)));
            tail = tail.next.as_mut().unwrap();

            p = p.and_then(|n| n.next);
            q = q.and_then(|n| n.next);
        }

        dummy.next
    }
}

fn build_list(nums: &[i32]) -> Option<Box<ListNode>> {
    let mut dummy = Box::new(ListNode::new(0));
    let mut tail = &mut dummy;

    for &x in nums {
        tail.next = Some(Box::new(ListNode::new(x)));
        tail = tail.next.as_mut().unwrap();
    }

    dummy.next
}

fn to_vec(mut node: Option<Box<ListNode>>) -> Vec<i32> {
    let mut out = vec![];
    while let Some(n) = node {
        out.push(n.val);
        node = n.next;
    }
    out
}

fn main() {
    let l1 = build_list(&[2, 4, 3]);
    let l2 = build_list(&[5, 6, 4]);
    let res = Solution::add_two_numbers(l1, l2);
    println!("{:?}", to_vec(res));
}
