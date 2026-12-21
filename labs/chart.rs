fn count(s: &[u8]) -> u64 {
    let n=s.len();
    assert!((1..=12).contains(&n));
    let mut c=vec![vec![0u64;n+1];n];
    for (i,&x) in s.iter().enumerate() {
        c[i][i+1]=u64::from(x==b'x');
    }
    for w in 2..=n {
        for i in 0..=n-w {
            let j=i+w;
            c[i][j]=(i+1..j).map(|k| c[i][k]*c[k][j]).sum();
        }
    }
    c[0][n]
}

fn main() {
    if std::env::args().nth(1).as_deref()==Some("--test") {
        for n in 1..=8 {
            let mut choose=1u64;
            for i in 1..n {
                choose=choose*(n+i-1) as u64/i as u64;
            }
            let oracle=choose/n as u64;
            for mask in 0..(1<<n) {
                let s:Vec<_>=(0..n).map(|i| if mask & (1<<i)==0 { b'x' } else { b'y' }).collect();
                assert_eq!(count(&s),if mask==0 { oracle } else { 0 });
            }
        }
        println!("passed 510 oracle cases");
    } else {
        for s in ["x","xxx","xxxx","xxy"] {
            println!("{s}: {}", count(s.as_bytes()));
        }
    }
}
