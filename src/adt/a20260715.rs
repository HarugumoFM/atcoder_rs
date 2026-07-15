use proconio::input;
use itertools::{Itertools,sorted};
use core::num;
use std::collections::{HashMap, HashSet, BTreeSet, BTreeMap, BinaryHeap};
use std::io::{self, BufRead};
use std::vec;
use std::cmp::{max, min};
use std::cmp::Reverse;
use std::collections::VecDeque;
 
pub fn e() {
    let mut mask = 0 as i64;
    let mut vec = Vec::new();
    for i in 0..12 {
        mask += 1;
        vec.push(mask);
        mask *= 10;
    }

    let mut set = BTreeSet::new();
    for i in 0..12 {
        for j in 0..12 {
            for k in 0..12 {
                set.insert(vec[i] + vec[j] + vec[k]);
            }
        }
    }
    input!{
        n:usize
    }
    println!("{}",set.iter().nth(n-1).unwrap());
}

pub fn g() {
    input!{
        n:usize
    }
    let mask =  998244353;
    let mut x = 0 as i64;
    let mut y = 0 as i64;
    let mut a = (1,1);
    for i in 0..n {
        input!{
            _x:i64,
            _y:i64,
        }
        let mut _newa = (0,0);
        if _x != x {
            _newa.0 += a.0;
        }
        if _x != y {
            _newa.0 += a.1;
        }
        if _y != x {
            _newa.1 += a.0;
        }
        if _y != y {
            _newa.1 += a.1;
        }
        x = _x;
        y = _y;
        if i == 0 {
            continue;
        }
        _newa.1 = _newa.1 % mask;
        _newa.0 = _newa.0 % mask;
        a = _newa;
    }
    println!("{}", (a.0 + a.1) % mask);
}
 
