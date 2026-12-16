use proconio::input;
use itertools::{Itertools,sorted};
use core::num;
use std::collections::{HashMap, HashSet, BTreeSet, BTreeMap, BinaryHeap};
use std::hash::Hash;
use std::io::{self, BufRead};
use std::vec;
use std::cmp::{max, min};
use std::cmp::Reverse;
use std::collections::VecDeque;


fn main() {
    input!{
        n:usize,
        l:i64,
        r:i64,
        a:[i64;n]
    };
    let mut res = Vec::new();
    for x in a.iter() {
        let mut key = l;
        let mut max = i64::MAX;
        for i in l..=r {
            if max > (i-x).abs() {
                max = (i-x).abs();
                key = i;
            }
        }
        res.push(key);
    }
    println!("{}", res.iter().join(" "));
    
}