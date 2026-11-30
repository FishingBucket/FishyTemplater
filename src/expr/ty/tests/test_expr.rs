use assert_struct::assert_struct;

use crate::expr::{
    ast::{BinOp, CompOp, Expr, ExprKind, UnOp},
    parse::{
        lexer::Lexer,
        parser::{ParseError, Parser},
    },
    ty::{
        infer::{TypeError, infer_expression},
        symbol::SymbolTable,
        types::{Type, TypeTable},
    },
};

use crate::expr::ty::tests::util::parse;

#[test]
fn test_literals() {
    assert_struct!(
        parse("1"),
        Ok(Expr {
            data: ExprKind::IntLiteral(1),
            ty: Type::Int,
            ..
        })
    );
    assert_struct!(
        parse("1.25"),
        Ok(Expr {
            data: ExprKind::FloatLiteral(1.25),
            ty: Type::Float,
            ..
        })
    );
    assert_struct!(
        parse("true"),
        Ok(Expr {
            data: ExprKind::BoolLiteral(true),
            ty: Type::Bool,
            ..
        })
    );
    assert_struct!(
        parse("\"hello\""),
        Ok(Expr {
            data: ExprKind::StringLiteral("hello"),
            ty: Type::String,
            ..
        })
    );
    assert_struct!(
        parse("null"),
        Ok(Expr {
            data: ExprKind::None,
            ty: Type::None,
            ..
        })
    );
}

#[test]
fn test_binop() {
    assert_struct!(
        parse("1 + 2"),
        Ok(Expr {
            data: ExprKind::BinOp {
                *left: Expr {
                    data: ExprKind::IntLiteral(1),
                    ty: Type::Int,
                    ..
                },
                operator: BinOp::Add,
                *right: Expr {
                    data: ExprKind::IntLiteral(2),
                    ty: Type::Int,
                    ..
                }
            },
            ty: Type::Int,
            ..
        })
    );
    assert_struct!(
        parse("1 + 2.5"),
        Ok(Expr {
            data: ExprKind::BinOp {
                *left: Expr {
                    data: ExprKind::IntLiteral(1),
                    ty: Type::Int,
                    ..
                },
                operator: BinOp::Add,
                *right: Expr {
                    data: ExprKind::FloatLiteral(2.5),
                    ty: Type::Float,
                    ..
                }
            },
            ty: Type::Float,
            ..
        })
    );
    assert_struct!(
        parse("1 && 2"),
        Ok(Expr {
            data: ExprKind::BinOp {
                *left: Expr {
                    data: ExprKind::IntLiteral(1),
                    ty: Type::Int,
                    ..
                },
                operator: BinOp::And,
                *right: Expr {
                    data: ExprKind::IntLiteral(2),
                    ty: Type::Int,
                    ..
                }
            },
            ty: Type::Bool,
            ..
        })
    );
    assert_struct!(
        parse("1 / 2"),
        Ok(Expr {
            data: ExprKind::BinOp {
                *left: Expr {
                    data: ExprKind::IntLiteral(1),
                    ty: Type::Int,
                    ..
                },
                operator: BinOp::Divide,
                *right: Expr {
                    data: ExprKind::IntLiteral(2),
                    ty: Type::Int,
                    ..
                }
            },
            ty: Type::Float,
            ..
        })
    );
}

#[test]
fn test_unop() {
    assert_struct!(
        parse("!(-1)"),
        Ok(Expr {
            data: ExprKind::UnOp {
                operator: UnOp::Not,
                *value: Expr {
                    data: ExprKind::Grouping {
                        *0: Expr {
                            data: ExprKind::UnOp {
                                operator: UnOp::Negative,
                                *value: Expr {
                                    data: ExprKind::IntLiteral(1),
                                    ty: Type::Int,
                                    ..
                                }
                            },
                            ty: Type::Int,
                            ..
                        }
                    },
                    ty: Type::Int,
                    ..
                }
            },
            ty: Type::Bool,
            ..
        })
    );
}

#[test]
fn test_compare() {
    assert_struct!(
        parse("1 < 2 < 3"),
        Ok(Expr {
            data: ExprKind::Compare {
                operators: [CompOp::Less, CompOp::Less],
                values: [
                    Expr {
                        data: ExprKind::IntLiteral(1),
                        ty: Type::Int,
                        ..
                    },
                    Expr {
                        data: ExprKind::IntLiteral(2),
                        ty: Type::Int,
                        ..
                    },
                    Expr {
                        data: ExprKind::IntLiteral(3),
                        ty: Type::Int,
                        ..
                    }
                ]
            },
            ty: Type::Bool,
            ..
        })
    )
}

#[test]
fn test_arrow() {
    assert_struct!(
        parse("1 -> 2"),
        Ok(Expr {
            data: ExprKind::Arrow {
                *predicate: Expr {
                    data: ExprKind::IntLiteral(1),
                    ty: Type::Int,
                    ..
                },
                *then: Expr {
                    data: ExprKind::IntLiteral(2),
                    ty: Type::Int,
                    ..
                }
            },
            ty: Type::Maybe {
                *0: Type::Int
            },
            ..
        })
    );
    assert_struct!(
        parse("1 -> 2 -> 3"),
        Ok(Expr {
            data: ExprKind::Arrow {
                *predicate: Expr {
                    data: ExprKind::IntLiteral(1),
                    ty: Type::Int,
                    ..
                },
                *then: Expr {
                    data: ExprKind::Arrow {
                        *predicate: Expr {
                            data: ExprKind::IntLiteral(2),
                            ty: Type::Int,
                            ..
                        },
                        *then: Expr {
                            data: ExprKind::IntLiteral(3),
                            ty: Type::Int,
                            ..
                        }
                    },
                    ty: Type::Maybe {
                        *0: Type::Int
                    },
                    ..
                }
            },
            ty: Type::Maybe {
                *0: Type::Int
            },
            ..
        })
    );
    assert_struct!(
        parse("(1 -> 2) -> 3"),
        Ok(Expr {
            data: ExprKind::Arrow {
                *predicate: Expr {
                    data: ExprKind::Grouping {
                        *0: Expr {
                            data: ExprKind::Arrow {
                                *predicate: Expr {
                                    data: ExprKind::IntLiteral(1),
                                    ty: Type::Int,
                                    ..
                                },
                                *then: Expr {
                                    data: ExprKind::IntLiteral(2),
                                    ty: Type::Int,
                                    ..
                                }
                            },
                            ty: Type::Maybe {
                                *0: Type::Int
                            },
                            ..
                        }
                    },
                    ty: Type::Maybe {
                        *0: Type::Int
                    },
                    ..
                },
                *then: Expr {
                    data: ExprKind::IntLiteral(3),
                    ty: Type::Int,
                    ..
                }
            },
            ty: Type::Maybe {
                *0: Type::Int
            },
            ..
        })
    );
}

#[test]
fn test_if() {
    assert_struct!(
        parse("true ? 0 : -1"),
        Ok(Expr {
            data: ExprKind::If {
                *condition: Expr {
                    data: ExprKind::BoolLiteral(true),
                    ty: Type::Bool,
                    ..
                },
                *branch_true: Expr {
                    data: ExprKind::IntLiteral(0),
                    ty: Type::Int,
                    ..
                },
                *branch_false: Expr {
                    data: ExprKind::UnOp {
                        operator: UnOp::Negative,
                        *value: Expr {
                            data: ExprKind::IntLiteral(1),
                            ty: Type::Int,
                            ..
                        }
                    },
                    ty: Type::Int,
                    ..
                }
            },
            ty: Type::Int,
            ..
        })
    )
}
