//! A small FIFO reviewer model with explicit accounting for deferrals.
use std::collections::VecDeque;

type Outcome = (Vec<(usize, usize)>, usize);

fn schedule(arrivals: &[usize], duration: usize, cap: usize) -> Outcome {
    let mut finishes = VecDeque::new();
    let (mut admitted, mut deferred) = (Vec::new(), 0);
    for (now, &count) in arrivals.iter().enumerate() {
        while matches!(finishes.front(), Some(&t) if t <= now) {
            finishes.pop_front();
        }
        for _ in 0..count {
            if finishes.len() == cap {
                deferred += 1;
                continue;
            }
            let done = finishes.back().copied().unwrap_or(now) + duration;
            finishes.push_back(done);
            admitted.push((now, done));
        }
    }
    (admitted, deferred)
}

fn tick_oracle(arrivals: &[usize], duration: usize, cap: usize) -> Outcome {
    let mut waiting = VecDeque::new();
    let (mut now, mut progress, mut deferred) = (0, 0, 0);
    let mut admitted = Vec::new();
    while now < arrivals.len() || !waiting.is_empty() {
        let count = arrivals.get(now).copied().unwrap_or(0);
        let room = count.min(cap - waiting.len());
        waiting.extend((0..room).map(|_| now));
        deferred += count - room;
        if !waiting.is_empty() {
            progress += 1;
            if progress == duration {
                admitted.push((waiting.pop_front().unwrap(), now + 1));
                progress = 0;
            }
        }
        now += 1;
    }
    (admitted, deferred)
}

fn verify() {
    let mut checked = 0;
    for mut code in 0..4usize.pow(6) {
        let mut arrivals = [0; 6];
        for count in &mut arrivals {
            *count = code % 4;
            code /= 4;
        }
        for duration in 1..=3 {
            for cap in 1..=4 {
                let actual = schedule(&arrivals, duration, cap);
                assert_eq!(actual, tick_oracle(&arrivals, duration, cap));
                assert_eq!(actual.0.len() + actual.1, arrivals.iter().sum());
                assert!(actual.0.iter().all(|&(a,b)| b >= a+duration));
                checked += 1;
            }
        }
    }
    assert_eq!(checked, 49152);
    assert_eq!(schedule(&[3,0,1],2,1), (vec![(0,2),(2,4)],2));
    assert_eq!(schedule(&[3,0,1],2,3), (vec![(0,2),(0,4),(0,6),(2,8)],0));
    println!("{checked} trace and policy checks; deferred demand remains visible");
}

fn main() {
    verify();
}

#[test]
fn exhaustive_traces() {
    verify();
}
