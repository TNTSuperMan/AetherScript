use crate::interner::IdentifierId;

#[derive(Clone, Debug)]
pub enum Type {
    Primitive(PrimitiveType),
    Impritive { mutable: bool, typ: ImprimitiveType },
}

#[derive(Clone, Debug)]
pub enum PrimitiveType {
    Smi,
    Float,
    Bigint,
    Str,
    Bool,
    Unique,
    None,
}

#[derive(Clone, Debug)]
pub enum ImprimitiveType {
    Array(Box<Type>),
    Tuple(Box<[Type]>),
    Identifier {
        name: IdentifierId,
        generics: Box<[Type]>,
    },
}

#[derive(Clone, Debug)]
pub struct GenericArg {
    pub name: IdentifierId,
    pub base: Option<Trait>,
}

#[derive(Clone, Debug)]
pub struct Trait {
    pub name: IdentifierId,
    pub generics: Box<[Type]>,
}
