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
    input!{
        n:usize,
        a:[i64;n]
    };
    let mut set = HashSet::new();
    for i in 0..n {
        set.insert(a[i]);
    }
    input!{
        m:usize,
        b:[i64;m],
    };
    let mut set2 = HashSet::new();
    for j in 0..m {
        for num in set.iter() {
            set2.insert(b[j] + num);           
        }
    }
    input!{
        l:usize,
        c:[i64;l],
    };
    let mut set3 = HashSet::new();
    for k in 0..l {
        for num in set2.iter() {
            set3.insert(c[k] + num);
        }
    }
    input!{
        o:usize,
        d:[i64;o]
    }
    for num in d.iter() {
        if set3.contains(num) {
            println!("Yes");
        } else {
            println!("No");
        }
    }
}

pub fn f() {
    input!{
        n:usize,
        s:String
    };
    let mut sum = 0 as i64;
    let _s:Vec<char> = s.chars().collect();
    let mut key = '0';
    let mut map = HashMap::new();
    for c in _s.iter() {
        if *c != key {
            if let Some(item) = map.get_mut(&key) {
                if *item < sum {
                    *item = sum;
                }
            } else {
                map.insert(key, sum);
            }
            key = *c;
            sum = 1;
        } else {
            sum += 1;
        }
    }
    if let Some(item) = map.get_mut(&key) {
        if *item < sum {
            *item = sum;
        }
    } else {
        map.insert(key, sum);
    }
    let mut res = 0 as i64;
    for item in map.iter() {
        res += item.1;
    }

    println!("{}", res);
}

pub fn g() {
     input!{
        n:usize,
        s:String
    };
    let mut res:VecDeque<usize> = VecDeque::new();
    let mut _s:Vec<char> = s.chars().collect();
    _s.reverse();
    res.push_back(n);
    let mut key = n;
    for i in 0..n {
        key -= 1;
        if _s[i] == 'L' {
            res.push_back(key);
        } else {
            res.push_front(key);
        }
    }
    println!("{}", res.iter().join(" "));
}
 
