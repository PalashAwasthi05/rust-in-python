use std::fmt;
use std::ops::{Add, Index, IndexMut, Mul};

#[derive(Clone, Debug, PartialEq)]
struct Matrix { rows: usize, cols: usize, data: Vec<f64> }

impl Matrix {
    fn zeros(rows: usize, cols: usize) -> Self { Matrix { rows, cols, data: vec![0.0; rows * cols] } }
    fn identity(n: usize) -> Self { let mut m = Self::zeros(n, n); for i in 0..n { m[(i, i)] = 1.0; } m }
    fn from_rows(rows: &[&[f64]]) -> Self {
        let cols = rows[0].len();
        assert!(rows.iter().all(|r| r.len() == cols), "ragged rows");
        Matrix { rows: rows.len(), cols, data: rows.iter().flat_map(|r| r.iter().copied()).collect() }
    }
    fn transpose(&self) -> Self {
        let mut t = Self::zeros(self.cols, self.rows);
        for r in 0..self.rows { for c in 0..self.cols { t[(c, r)] = self[(r, c)]; } }
        t
    }
    fn determinant(&self) -> f64 {
        assert_eq!(self.rows, self.cols);
        let mut m = self.clone();
        let n = self.rows;
        let mut det = 1.0;
        for col in 0..n {
            let pivot = (col..n).max_by(|&a, &b| m[(a, col)].abs().partial_cmp(&m[(b, col)].abs()).unwrap()).unwrap();
            if m[(pivot, col)].abs() < 1e-12 { return 0.0; }
            if pivot != col {
                for k in 0..n { m.data.swap(pivot * n + k, col * n + k); }
                det = -det;
            }
            det *= m[(col, col)];
            for r in col + 1..n {
                let f = m[(r, col)] / m[(col, col)];
                for k in col..n { let v = m[(col, k)]; m[(r, k)] -= f * v; }
            }
        }
        det
    }
    fn solve(&self, b: &[f64]) -> Option<Vec<f64>> {
        let n = self.rows;
        let mut aug = Self::zeros(n, n + 1);
        for r in 0..n { for c in 0..n { aug[(r, c)] = self[(r, c)]; } aug[(r, n)] = b[r]; }
        for col in 0..n {
            let pivot = (col..n).fold(col, |best, r| if aug[(r, col)].abs() > aug[(best, col)].abs() { r } else { best });
            if aug[(pivot, col)].abs() < 1e-12 { return None; }
            for k in 0..=n { aug.data.swap(pivot * (n + 1) + k, col * (n + 1) + k); }
            let p = aug[(col, col)];
            for k in col..=n { aug[(col, k)] /= p; }
            for r in 0..n {
                if r != col {
                    let f = aug[(r, col)];
                    for k in col..=n { let v = aug[(col, k)]; aug[(r, k)] -= f * v; }
                }
            }
        }
        Some((0..n).map(|r| aug[(r, n)]).collect())
    }
}

impl Index<(usize, usize)> for Matrix {
    type Output = f64;
    fn index(&self, (r, c): (usize, usize)) -> &f64 { &self.data[r * self.cols + c] }
}
impl IndexMut<(usize, usize)> for Matrix {
    fn index_mut(&mut self, (r, c): (usize, usize)) -> &mut f64 { &mut self.data[r * self.cols + c] }
}
impl<'a> Mul for &'a Matrix {
    type Output = Matrix;
    fn mul(self, rhs: &Matrix) -> Matrix {
        assert_eq!(self.cols, rhs.rows, "dimension mismatch");
        let mut out = Matrix::zeros(self.rows, rhs.cols);
        for i in 0..self.rows { for j in 0..rhs.cols {
            out[(i, j)] = (0..self.cols).map(|k| self[(i, k)] * rhs[(k, j)]).sum();
        } }
        out
    }
}
impl Add for Matrix {
    type Output = Matrix;
    fn add(mut self, rhs: Matrix) -> Matrix { for (a, b) in self.data.iter_mut().zip(&rhs.data) { *a += b; } self }
}
impl fmt::Display for Matrix {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        for r in 0..self.rows {
            let row: Vec<String> = (0..self.cols).map(|c| format!("{:8.3}", self[(r, c)])).collect();
            writeln!(f, "[{}]", row.join(" "))?;
        }
        Ok(())
    }
}

fn main() {
    let a = Matrix::from_rows(&[&[2.0, -1.0, 0.0], &[-1.0, 2.0, -1.0], &[0.0, -1.0, 2.0]]);
    let b = Matrix::from_rows(&[&[1.0, 2.0], &[3.0, 4.0], &[5.0, 6.0]]);
    print!("A =\n{}", a);
    print!("B^T =\n{}", b.transpose());
    print!("A*B =\n{}", &a * &b);
    print!("A+I =\n{}", a.clone() + Matrix::identity(3));
    println!("det(A) = {:.6}", a.determinant());
    let h = Matrix { rows: 4, cols: 4, data: (0..16).map(|k| { let (i, j) = (k / 4, k % 4); 1.0 / (i + j + 1) as f64 }).collect() };
    print!("H4 =\n{h}");
    println!("det(H4) = {:e}", h.determinant());
    println!("det(H4) = {:.3e}", h.determinant());
    println!("det(H4) = {:E}", h.determinant());
    let x = a.solve(&[1.0, 0.0, 1.0]).unwrap();
    println!("solve: {:?}", x);
    println!("solve rounded: {:?}", x.iter().map(|v| format!("{:.4}", v)).collect::<Vec<_>>());
    let singular = Matrix::from_rows(&[&[1.0, 2.0], &[2.0, 4.0]]);
    println!("singular det {} solve {:?}", singular.determinant(), singular.solve(&[1.0, 2.0]));
    let rot = Matrix::from_rows(&[&[0.0, -1.0], &[1.0, 0.0]]);
    let mut p = Matrix::identity(2);
    for _ in 0..4 { p = &p * &rot; }
    println!("rot^4 == I: {}", p == Matrix::identity(2));
    println!("{:>10.2}|{:<10.2}|{:^10.2}|{:+.1}|{:08.3}", 3.14159, -2.5, 1.0 / 3.0, 7.0, -1.5);
    println!("{:?} {:?} {:?} {} {:e} {:?}", 1.0f64, 0.1 + 0.2, 1e21, 1e-7, 1234.5, 1e-7);
    println!("{:?} {} {:.0} {:.0} {:.1}", -0.0f64, -0.0f64, 0.5, 1.5, 0.25);
    println!("{:?}", a.transpose() == a);
    let bad = std::panic::catch_unwind(|| { let _ = &Matrix::zeros(2, 3) * &Matrix::zeros(2, 3); });
    println!("mismatch panicked: {}", bad.is_err());
}
