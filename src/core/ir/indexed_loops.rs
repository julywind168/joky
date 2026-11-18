//! Bind a zero-based UInt64 index after each successful iterator step.
use super::*;
use crate::parser::ast::IndexedLoop;

impl FunctionPlan {
    pub(super) fn indexed_loop(
        &mut self,
        loop_: &IndexedLoop,
        vars: &mut HashMap<String, Binding>,
        functions: &HashMap<String, FunctionInfo>,
        suspends: bool,
        types: &TypeRegistry,
    ) -> Result<Flow, Error> {
        let span = loop_.span;
        let ident = |name: &str| Expr::Ident {
            name: name.into(),
            span,
        };
        let literal = |literal| Expr::Literal { literal, span };
        let mut exprs = vec![Expr::If {
            condition: Box::new(ident(&loop_.overflow)),
            then_branch: Box::new(Expr::Call {
                callee: "$joky_check.panic".into(),
                type_args: vec![],
                args: vec![literal(Literal::String("For index overflow".into()))],
                span,
            }),
            else_branch: None,
            span,
        }];
        if loop_.name != "_" {
            exprs.push(Expr::Let {
                name: loop_.name.clone(),
                annotation: Some(Type::UInt64),
                value: Box::new(ident(&loop_.counter)),
                span,
            });
        }
        exprs.push(Expr::If {
            condition: Box::new(Expr::BinOp {
                op: BinOp::Eq,
                lhs: Box::new(ident(&loop_.counter)),
                rhs: Box::new(literal(Literal::UInt64(u64::MAX))),
                span,
            }),
            then_branch: Box::new(Expr::Assign {
                name: loop_.overflow.clone(),
                op: None,
                value: Box::new(literal(Literal::Bool(true))),
                span,
            }),
            else_branch: Some(Box::new(Expr::Assign {
                name: loop_.counter.clone(),
                op: Some(BinOp::Add),
                value: Box::new(literal(Literal::UInt64(1))),
                span,
            })),
            span,
        });
        exprs.push(loop_.body.clone());
        self.expr(
            &Expr::Block { exprs, span },
            vars,
            functions,
            suspends,
            types,
        )
    }
}
