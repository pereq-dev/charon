//! The error branches of `?` used to dilute the flow heuristic used to find where the branches of a
//! switch join. As a consequence, the code after the `if` below was duplicated in every branch;
//! with more nesting, this made bodies explode.
pub fn f(b: bool) -> Result<u32, ()> {
    if b { Ok(1) } else { Err(()) }
}

pub fn g(c: &[bool], v: Vec<u8>, w: Option<Vec<u8>>) -> Result<u32, ()> {
    let a = vec![1u8];
    let r = if c[0] && w.is_some() {
        f(c[1])?
    } else {
        f(c[2])?
    };
    let x = f(c[3])?;
    let y = f(c[4])?;
    drop(a);
    drop(v);
    Ok(r + x + y)
}
