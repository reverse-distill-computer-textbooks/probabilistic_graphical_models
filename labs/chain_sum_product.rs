//! Exact sum-product on a four-position binary chain.
const N: usize = 4;
const T: [[u64; 2]; 2] = [[3, 1], [1, 3]];
const START: [u64; 2] = [1, 1];
type Chain = [[u64; 2]; N];

fn messages(e: &Chain) -> Chain {
    let mut left = [[0; 2]; N];
    left[0] = START;
    for i in 1..N {
        left[i] = std::array::from_fn(|y| {
            (0..2).map(|x| left[i - 1][x] * e[i - 1][x] * T[x][y]).sum()
        });
    }
    let mut right = [[1; 2]; N];
    for i in (0..N-1).rev() {
        right[i] = std::array::from_fn(|x| {
            (0..2).map(|y| T[x][y] * e[i + 1][y] * right[i + 1][y]).sum()
        });
    }
    std::array::from_fn(|i| std::array::from_fn(|x| left[i][x] * e[i][x] * right[i][x]))
}

fn enumerate_paths(e: &Chain) -> Chain {
    let mut masses = [[0; 2]; N];
    for mask in 0..(1usize << N) {
        let path: [usize; N] = std::array::from_fn(|i| (mask >> i) & 1);
        let mut w = START[path[0]];
        for (i, &x) in path.iter().enumerate() {
            w *= e[i][x];
            if i > 0 {
                w *= T[path[i - 1]][x];
            }
        }
        for (i, &x) in path.iter().enumerate() {
            masses[i][x] += w;
        }
    }
    masses
}

fn main() {
    if std::env::args().skip(1).eq(["--test".to_string()]) {
        let opts = [[1, 1], [1, 0], [0, 1], [0, 0], [1, 3]];
        for mut k in 0..625 {
            let e = std::array::from_fn(|_| {
                let pair = opts[k % 5];
                k /= 5;
                pair
            });
            let m = messages(&e);
            assert_eq!(m, enumerate_paths(&e));
            assert!(m.iter().all(|a| a[0] + a[1] == m[0][0] + m[0][1]));
        }
        println!("625 evidence patterns matched exact enumeration");
    } else {
        for (name, first) in [("unknown", [1, 1]), ("observed 1", [0, 1]), ("impossible", [0, 0])] {
            let mut e = [[1, 1]; N];
            e[0] = first;
            let [a, b] = messages(&e)[N - 1];
            if a + b == 0 {
                println!("{name}: posterior undefined");
            } else {
                println!("{name}: P(last=1)={b}/{}", a + b);
            }
        }
    }
}
