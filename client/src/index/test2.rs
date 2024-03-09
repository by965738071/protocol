use std::marker::PhantomData;

trait Trait: Default {}
impl<T: Default> Trait for T {}
trait AFunc<T> {
    fn call(&self) -> T;
}

trait BFunc {
    type Ty;
    fn call(&self) -> Self::Ty;
}

fn gen_afunc<T: Trait>() -> impl AFunc<T> {
    PhantomData
}

fn gen_bfunc<T: Trait>() -> impl BFunc<Ty = T> {
    PhantomData
}

fn gen_cfunc<T: Trait>() -> impl BFunc<Ty = T> {
    PhantomData
}

fn generic<T: Trait>() {
    c_func1::<T>(gen_afunc());
    c_func2::<T>(gen_bfunc());
    d_func1::<T>(gen_afunc());
    d_func2::<T>(gen_cfunc());
}
#[test]
fn main() {
    {
        generic::<i32>();
        generic::<i64>();
    }
    println!("execute `cargo run --features=check` if you have completed")
}

impl<T: Trait> AFunc<T> for PhantomData<T> {
    fn call(&self) -> T {
        T::default()
    }
}

impl<T: Trait> BFunc<T> for PhantomData<T> {
    type Ty = T;

    fn call(&self) -> Self::Ty {
        T::default()
    }
}

fn c_func1<T: Trait>(imp: impl AFunc<T>) -> T {
    imp.call()
}

fn c_func2<T: Trait>(imp: impl BFunc<Ty = T>) -> T {
    imp.call()
}

fn d_func1<T: Trait>(imp: impl AFunc<T>) -> impl Trait {
    imp.call()
}

fn d_func2<T: Trait>(imp: impl BFunc<Ty = T>) -> impl Trait {
    imp.call()
}
