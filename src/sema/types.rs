use crate::parser::ast::Type;

#[allow(dead_code)]
pub fn type_eq(a: &Type, b: &Type) -> bool {
    matches!(
        (a, b),
        (Type::Cqlo, Type::Cqlo)
            | (Type::Bulevo, Type::Bulevo)
            | (Type::Niz, Type::Niz)
            | (Type::Drobno, Type::Drobno)
            | (Type::Simvol, Type::Simvol)
            | (Type::Vremenno(_), Type::Vremenno(_))
    )
}
