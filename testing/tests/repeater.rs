//! Types of the defining crate through announce's `repeater`. `define_repeater!` needs
//! Rust 1.59, so this test is behind the `repeater` feature (on by default).
use flat_enum::announce::announce;
use flat_enum::{flat, into_flat, IntoFlat};

// Types of the defining crate through announce's `repeater`: `Local` is only relative here.
mod inner {
    #[derive(Debug, PartialEq)]
    pub struct Local(pub u8);
}
use inner::Local;

flat_enum::announce::define_repeater!(crate::__repeater);

#[announce(announce = ::flat_enum::announce, repeater = crate::__repeater)]
#[derive(Debug, PartialEq)]
pub enum Repeated<T> {
    R(Local, Vec<T>),
}

#[into_flat(RepeatedOuterFlat)]
#[derive(Debug, PartialEq)]
pub enum RepeatedOuter {
    #[flatten]
    Repeated(Repeated<u16>),
}

#[flat(RepeatedOuter)]
#[derive(Debug, PartialEq)]
pub enum RepeatedOuterFlat {}

#[test]
fn repeater() {
    let v = RepeatedOuter::Repeated(Repeated::R(Local(1), vec![2]));
    assert_eq!(v.into_flat(), RepeatedOuterFlat::R(Local(1), vec![2]));
}

// A generic flat enum with built-in derives: the carried types are plain trait projections
// (`<() as crate::__repeater::RepeaterK<(P,), KEY>>::Type`), which a derive takes, and the
// generic parameter of the nested enum is replaced inside them.
#[into_flat(GenericOuterFlat<P>)]
#[derive(Debug, PartialEq)]
pub enum GenericOuter<P> {
    #[flatten]
    Repeated(Repeated<P>),
    Other(P),
}

#[flat(GenericOuter<P>)]
#[derive(Debug, PartialEq, Clone)]
pub enum GenericOuterFlat<P> {}

impl ::core::clone::Clone for Local {
    fn clone(&self) -> Self {
        Local(self.0)
    }
}

#[test]
fn repeater_generic_flat_enum_with_derives() {
    let v = GenericOuter::Repeated(Repeated::R(Local(3), vec![4u32]));
    let f = v.into_flat();
    assert_eq!(f.clone(), GenericOuterFlat::R(Local(3), vec![4u32]));
    assert_eq!(format!("{:?}", f), "R(Local(3), [4])");
    assert_eq!(
        GenericOuter::from_flat(GenericOuterFlat::Other(5u8)),
        GenericOuter::Other(5u8)
    );
}
