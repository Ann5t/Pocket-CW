//! Small dense matrices. Use a common pivoting routine for rank, determinant,
//! inverse and simultaneous equations so inconsistent rows are never dropped.
use crate::{
    Angle, Array, D, DIM, MATH, ONE, Result, Value, ZERO, int,
    math::{dec, finite, max},
    require,
};
pub type Rows = Vec<Vec<D>>;
pub fn matrix(rows: Rows, vector: bool) -> Result<Array> {
    require(!rows.is_empty() && rows.len() <= 4, DIM)?;
    let n = rows[0].len();
    require(n > 0 && n <= 4 && rows.iter().all(|r| r.len() == n), DIM)?;
    if vector {
        require(rows.len() == 1 && (2..=3).contains(&n), DIM)?
    }
    Ok(Array { rows, vector })
}
pub fn vector(xs: Vec<D>) -> Result<Array> {
    matrix(vec![xs], true)
}
pub fn identity(n: usize) -> Array {
    let mut rows = vec![vec![ZERO; n]; n];
    for (i, r) in rows.iter_mut().enumerate() {
        r[i] = ONE
    }
    Array {
        rows,
        vector: false,
    }
}
fn dot(a: &[D], b: &[D]) -> D {
    a.iter().zip(b).fold(ZERO, |s, (&x, &y)| s + x * y)
}
fn length(a: &[D]) -> D {
    let m = a.iter().fold(ZERO, |s, x| max(s, x.abs()));
    if m.is_zero() {
        return ZERO;
    }
    m * a
        .iter()
        .fold(ZERO, |s, x| {
            let v = *x / m;
            s + v * v
        })
        .sqrt()
}
fn transposed(rows: &Rows) -> Rows {
    (0..rows[0].len())
        .map(|j| rows.iter().map(|r| r[j]).collect())
        .collect()
}
struct Reduced {
    rows: Rows,
    det: D,
    rank: usize,
}
fn eliminate(mut rows: Rows, n: usize) -> Result<Reduced> {
    let mut rank = 0;
    let mut det = ONE;
    let eps = dec("1e-36");
    for j in 0..n {
        let pivot = (rank..n).fold(rank, |p, i| {
            if rows[i][j].abs() > rows[p][j].abs() {
                i
            } else {
                p
            }
        });
        if rows[pivot][j].is_zero() {
            continue;
        }
        if rank != pivot {
            rows.swap(rank, pivot);
            det = -det;
        }
        let p = rows[rank][j];
        det *= p;
        for x in &mut rows[rank] {
            *x = finite(*x / p)?
        }
        let basis = rows[rank].clone();
        for (i, row) in rows.iter_mut().enumerate() {
            if i == rank {
                continue;
            }
            let f = row[j];
            for (x, &v) in row.iter_mut().zip(&basis) {
                let t = v * f;
                let diff = finite(*x - t)?;
                *x = if diff.abs() <= max(x.abs(), t.abs()) * eps {
                    ZERO
                } else {
                    diff
                };
            }
        }
        rank += 1;
    }
    Ok(Reduced {
        rows,
        det: if rank < n { ZERO } else { det },
        rank,
    })
}
pub fn simultaneous(rows: Rows) -> Result<Vec<D>> {
    let n = rows.len();
    require(
        n > 0 && n <= 4 && rows.iter().all(|row| row.len() == n + 1),
        DIM,
    )?;
    let r = eliminate(rows, n)?;
    if r.rank < n {
        return Err(if r.rows[r.rank..].iter().any(|row| !row[n].is_zero()) {
            "无解"
        } else {
            "无穷多解"
        });
    }
    Ok(r.rows.into_iter().map(|row| row[n]).collect())
}
impl Array {
    pub fn map(&self, mut f: impl FnMut(D, usize, usize) -> D) -> Value {
        let mut out = self.clone();
        for (i, row) in out.rows.iter_mut().enumerate() {
            for (j, x) in row.iter_mut().enumerate() {
                *x = f(*x, i, j)
            }
        }
        out.into()
    }
    fn scale(&self, s: D) -> Value {
        self.map(|x, _, _| x * s)
    }
    fn multiply(&self, b: &Array) -> Result<Array> {
        let (a, b) = (&self.rows, &b.rows);
        require(a[0].len() == b.len(), DIM)?;
        let cols = transposed(b);
        matrix(
            a.iter()
                .map(|row| cols.iter().map(|col| dot(row, col)).collect())
                .collect(),
            false,
        )
    }
    fn square(&self) -> Result<usize> {
        require(!self.vector && self.rows.len() == self.rows[0].len(), DIM)?;
        Ok(self.rows.len())
    }
    fn inverse(&self) -> Result<Array> {
        let n = self.square()?;
        let mut aug = self.rows.clone();
        for (r, id) in aug.iter_mut().zip(identity(n).rows) {
            r.extend(id)
        }
        let m = eliminate(aug, n)?;
        require(m.rank == n, MATH)?;
        matrix(m.rows.into_iter().map(|r| r[n..].to_vec()).collect(), false)
    }
}
pub fn function(name: &str, values: &[Value], angle: Angle) -> Result<Value> {
    require(
        values.len() == if name == "Angle" { 2 } else { 1 },
        crate::SYNTAX,
    )?;
    if name == "Identity" {
        return Ok(identity(int(values[0].real()?, 1, 4)? as usize).into());
    }
    let a = values[0].array()?;
    let row = &a.rows[0];
    match name {
        "Abs" | "abs" => Ok(if a.vector {
            length(row).into()
        } else {
            a.map(|x, _, _| x.abs())
        }),
        "UnitV" => {
            require(a.vector, DIM)?;
            let l = length(row);
            require(!l.is_zero(), MATH)?;
            Ok(a.scale(ONE / l))
        }
        "Angle" => {
            let b = values[1].array()?;
            require(a.vector && b.vector && row.len() == b.rows[0].len(), DIM)?;
            let b = &b.rows[0];
            let (l, r) = (length(row), length(b));
            require(!l.is_zero() && !r.is_zero(), MATH)?;
            let cos = row
                .iter()
                .zip(b)
                .fold(ZERO, |s, (x, y)| s + (*x / l) * (*y / r));
            Ok((crate::math::min(ONE, max(-ONE, cos)).acos() / angle.unit()).into())
        }
        "Trn" => {
            require(!a.vector, DIM)?;
            Ok(matrix(transposed(&a.rows), false)?.into())
        }
        "Det" => Ok(finite(eliminate(a.rows.clone(), a.square()?)?.det)?.into()),
        "Inv" => Ok(a.inverse()?.into()),
        _ => Err(crate::SYNTAX),
    }
}
pub fn binary(op: &str, x: &Value, y: &Value) -> Result<Value> {
    match (op, x, y) {
        ("^", Value::M(a), Value::N(b)) => {
            let n = int(b.real()?, -1, 3)?;
            if n == -1 {
                return Ok(a.inverse()?.into());
            }
            let mut out = identity(a.square()?);
            for _ in 0..n {
                out = out.multiply(a)?
            }
            Ok(out.into())
        }
        ("÷", Value::M(a), Value::N(b)) => {
            let k = b.real()?;
            require(!k.is_zero(), MATH)?;
            Ok(a.scale(ONE / k))
        }
        ("×", Value::M(a), Value::N(b)) | ("×", Value::N(b), Value::M(a)) => {
            Ok(a.scale(b.real()?))
        }
        (_, Value::M(a), Value::M(b)) if a.vector == b.vector => {
            if op == "×" && !a.vector {
                return Ok(a.multiply(b)?.into());
            }
            require(
                a.rows.len() == b.rows.len() && a.rows[0].len() == b.rows[0].len(),
                DIM,
            )?;
            let (u, v) = (&a.rows[0], &b.rows[0]);
            match op {
                "+" => Ok(a.map(|x, i, j| x + b.rows[i][j])),
                "−" => Ok(a.map(|x, i, j| x - b.rows[i][j])),
                "•" if a.vector => Ok(dot(u, v).into()),
                "×" if a.vector => {
                    let z = u.get(2).copied().unwrap_or(ZERO);
                    let w = v.get(2).copied().unwrap_or(ZERO);
                    Ok(vector(vec![
                        u[1] * w - z * v[1],
                        z * v[0] - u[0] * w,
                        u[0] * v[1] - u[1] * v[0],
                    ])?
                    .into())
                }
                _ => Err(DIM),
            }
        }
        _ => Err(DIM),
    }
}
