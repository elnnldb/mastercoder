pub fn overlap(a:[f64;4], b:[f64;4]) -> bool {
    let x1=a[0].max(b[0]); let y1=a[1].max(b[1]);
    let x2=a[2].min(b[2]); let y2=a[3].min(b[3]);
    (x2-x1).max(0.0)*(y2-y1).max(0.0) > 0.0
}
#[cfg(test)] mod tests { use super::*; #[test] fn y(){assert!(overlap([0.,0.,2.,2.],[1.,1.,3.,3.]));} }
