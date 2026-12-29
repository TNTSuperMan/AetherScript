use crate::{
    ast::{
        func::Func,
        types::{GenericArg, Trait, Type},
    },
    interner::IdentifierId,
};
use std::collections::BTreeMap;

#[derive(Clone, Debug)]
pub struct Struct {
    pub name: IdentifierId,
    pub generics: Box<[GenericArg]>,
    pub fields: BTreeMap<IdentifierId, Type>,
}

#[derive(Clone, Debug)]
pub struct Enum {
    pub name: IdentifierId,
    pub generics: Box<[GenericArg]>,
    pub variants: BTreeMap<IdentifierId, EnumVariant>,
}
#[derive(Clone, Debug)]
pub enum EnumVariant {
    Tuply(Box<[Type]>),
    Structy(BTreeMap<IdentifierId, Type>),
}

#[derive(Clone, Debug)]
pub struct Impl {
    pub generics: Box<[GenericArg]>,
    pub impl_trait: Option<Trait>,
    pub target: Type,
    pub funcs: Box<[Func]>,
}
