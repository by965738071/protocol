#[derive(Debug)]
struct Struct<'a, 'b> {
    field_a: Option<&'a ()>,
    field_b: fn(&'b ()),
}

impl<'a, 'b> Struct<'a, 'b> {
    fn new(data: &'a (), func: fn(&'b ())) -> Self {
        Self {
            field_a: Some(data),
            field_b: func,
        }
    }
}

trait TraitAssociatedLifetime<'a> {
    type AssociatedType<'x>
    where
        Self: 'x + 'a;
    fn get_inner_fn(&mut self) -> (Self::AssociatedType<'a>, &'a ());
}

impl<'a, 'b> TraitAssociatedLifetime<'a> for Struct<'a, 'b>
where
    'a: 'b,
{
    type AssociatedType<'x> = fn(&'x ())
    where
    Self: 'x + 'a;

    fn get_inner_fn(&mut self) -> (Self::AssociatedType<'a>, &'a ())
    where
        'b: 'a,
    {
        (self.field_b, self.field_a.unwrap())
    }
}

fn function<'a>(_: &'a ()) {}

#[test]
fn main() {
    {
        let empty = ();
        let mut obj = Struct::new(&empty, function);
        let (func, data) = obj.get_inner_fn();
        println!("{:#?}", obj);
        func(data);
    }
    println!("execute `cargo run` if you have completed")
}
