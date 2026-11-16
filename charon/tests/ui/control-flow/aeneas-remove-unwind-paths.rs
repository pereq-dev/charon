//@ no-default-options
//@ charon-args=--preset=aeneas
//! With `--preset=aeneas`, unwind edges go straight to `unwind_continue` instead of each call
//! getting its own copy of the cleanup path that drops all the live locals.
pub fn f(b: bool) -> Result<u32, ()> {
    if b { Ok(1) } else { Err(()) }
}

pub fn g(b: bool) -> Result<u32, ()> {
    let a = vec![1u8];
    let x = f(b)?;
    let c = vec![2u8];
    let y = f(b)?;
    drop((a, c));
    Ok(x + y)
}
