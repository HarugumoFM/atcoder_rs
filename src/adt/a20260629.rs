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
        q:usize,
    }
    let mut dic = BTreeMap::new();

    for i in 0..q {
        input!{
            a:usize
        }
        if a == 1 {
            input!{
                x: i64,
            }
            if !dic.contains_key(&x) {
                dic.insert(x, 0);
            }
            *dic.get_mut(&x).unwrap() += 1;
        } else if a ==2 {
            input!{
                x: i64,
                c: usize,
            }
            if dic.contains_key(&x) {
                let val = dic.get(&x).unwrap();
                if *val > c {
                    *dic.get_mut(&x).unwrap() -= c;
                } else {
                    dic.remove(&x);
                }
            }

        } else {
            println!("{}", dic.last_key_value().unwrap().0 -dic.first_key_value().unwrap().0);

        }
    }
}
 
pub fn f() {
     input!{
        t:usize,
    }
    for i in 0..t {
        input!{
            n:usize,
            h:i64,
        }
        let mut h_max = h;
        let mut h_min = h;
        let mut last_time = 0 as i64;
        let mut is_clear = true;
        for i in 0..n {
            input!{
                t:i64,
                l:i64,
                u:i64,
            }
            if !is_clear {
                continue;
            }
            let interval = t -last_time;
            let mut _min = max(0 as i64, h_min - interval);
            let mut _max = h_max + interval;
            if l > _min {
                h_min = l;
            } else {
                h_min = _min;
            }
            if u < _max {
                h_max = u;
            } else {
                h_max = _max;
            }
            if h_min > h_max {
                is_clear = false;
            }
            last_time = t;

        }
        if is_clear {
            println!("Yes");
        } else {
            println!("No");
        }
    }

}
 

pub fn g() {
    input!{
        n:usize,
    }
    let max = (n/12).isqrt();
    let mut is_prime = vec![true; max+1];
    is_prime[1] = false;
    let mut i = 2;
    while i* i <= max {
        if is_prime[i] {
            let mut j = i * i;
            while j <= max {
                is_prime[j] = false;
                j += i;
            }
        }
        i += 1;
    }
    let mut primes: Vec<usize> =(2..=max).filter(|&i| is_prime[i]).collect();
    let mut l = primes.len();
    let mut sum = 0;
    for i in 0..l-2 {
        let mut idx = l-1;
        let mut is_first = true;
        for j in i+1..l-1 {
            let mut _max = (n/(primes[i] * primes[i] * primes[j])).isqrt();
            if is_first {
                is_first = false;
                idx = primes.partition_point(|&a| a <= _max);
                if idx == 0 {
                    break;
                }
                idx -=1;
            } else {
                while(primes[idx] > _max && idx >0) {
                    idx -=1;
                }
            }
            if idx == 0 {
                break;
            }
            //println!("{} {} {}", primes[i],primes[j],primes[idx]);
            if idx > j {
                sum += idx -j;
            }
        }
    }
    println!("{}", sum);

}
 
