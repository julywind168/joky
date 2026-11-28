use super::*;
use crate::backends::interp::{
    lower_function, lower_unoptimized, BytecodeModule, Execution, Frame, Poll, Value,
};
use crate::core::ir::ModulePlan;
use crate::{ErrorCode, TypeRegistry};
use std::sync::Arc;

pub(super) fn compile(source: &str, name: &str, optimized: bool) -> BytecodeFunction {
    let ast = crate::parser::parse(source).unwrap();
    let plan = ModulePlan::with_import_layouts_and_types(
        &ast,
        &HashMap::new(),
        &TypeRegistry::default().with_prelude(false),
    )
    .unwrap();
    let lower = if optimized {
        lower_function
    } else {
        lower_unoptimized
    };
    let ids = plan
        .functions
        .keys()
        .enumerate()
        .map(|(id, name)| (name.clone(), id))
        .collect();
    lower(
        &plan.functions[name],
        &plan.bodies[name],
        &ids,
        &mut HashMap::new(),
        &mut Default::default(),
        &HashMap::new(),
    )
    .unwrap()
}

pub(super) fn run(function: Arc<BytecodeFunction>, args: &[i32]) -> Result<i32, ErrorCode> {
    run_with_callees(function, args, Vec::new())
}

fn run_with_callees(
    function: Arc<BytecodeFunction>,
    args: &[i32],
    callees: Vec<Arc<BytecodeFunction>>,
) -> Result<i32, ErrorCode> {
    let module = BytecodeModule {
        request_contracts: Default::default(),
        _parallel_charge: None,
        parallel: Default::default(),
        parallel_hosts: Default::default(),
        files: None,
        sources: Default::default(),
        version: crate::runtime::suspension::ModuleId(0),
        task_targets: Default::default(),
        task_entries: Default::default(),
        functions: Default::default(),
        callees: callees
            .into_iter()
            .map(crate::backends::interp::Callee::User)
            .collect(),
    };
    let args: Vec<_> = args.iter().copied().map(Value::Int32).collect();
    let frame = Frame::new(function, args.iter()).unwrap();
    match Execution::new(frame, crate::vm::InterpreterLimits::default(), false).poll(&module) {
        Poll::Complete(Value::Int32(value)) => Ok(value),
        Poll::Failed(error) => Err(error.code()),
        _ => panic!("Expected an Int32 result or a structured failure"),
    }
}

#[test]
fn jump_merges_and_mutable_snapshots_match_unoptimized_execution() {
    let source = r#"
        fn f(seed: Int32, n: Int32) -> Int32 {
            var x = seed; var total = 0; var i = 0
            while i < n {
                i = i + 1
                i == 2 && (continue);
                let saved = x
                x = x + i
                let next = if i < 6 { x } else { break }
                total = total + saved + next
                if i == 4 { return total + (x = x + 10; x) }
            }
            return total + x
        }
    "#;
    let original = Arc::new(compile(source, "f", false));
    let optimized = Arc::new(compile(source, "f", true));
    for seed in [i32::MIN, -9, 0, 1, i32::MAX] {
        for n in [0, 1, 2, 3, 4, 8] {
            let mut x: i32 = seed;
            let mut total: i32 = 0;
            for i in 1..=n {
                if i == 2 {
                    continue;
                }
                let saved = x;
                x = x.wrapping_add(i);
                if i >= 6 {
                    break;
                }
                total = total.wrapping_add(saved).wrapping_add(x);
                if i == 4 {
                    x = x.wrapping_add(10);
                    break;
                }
            }
            let expected = Ok(total.wrapping_add(x));
            assert_eq!(run(original.clone(), &[seed, n]), expected);
            assert_eq!(run(optimized.clone(), &[seed, n]), expected);
        }
    }
    let source = include_str!("../../../../tests/fixtures/jumps.jk");
    for (name, expected) in [
        ("break_join", 6),
        ("nested_breaks", 66),
        ("continue_condition", 8),
        ("short_circuit_jumps", 8),
    ] {
        for optimized in [false, true] {
            assert_eq!(
                run(Arc::new(compile(source, name, optimized)), &[]),
                Ok(expected)
            );
        }
    }
}

#[test]
fn conditional_joins_and_short_circuit_writes_match_unoptimized_execution() {
    let source = r#"
        fn f(seed: Int32, n: Int32) -> Int32 {
            var x = seed; var y = 0; var i = 0
            while i < n && i < 8 {
                let saved = x
                x = if i < 3 { x * 3 + 1 } else if x < 0 { -x } else { x + 7 }
                let selected = (x > 0 && (y = y + 1; true)) || (y = y - 1; false)
                y = if selected { y + saved } else { y - saved }
                i = i + 1
            }
            x + y
        }
    "#;
    let original = Arc::new(compile(source, "f", false));
    let optimized = Arc::new(compile(source, "f", true));
    for seed in [i32::MIN, -100, -1, 0, 1, 100, i32::MAX] {
        for n in [0, 1, 3, 5, 8, 10] {
            let mut x: i32 = seed;
            let mut y: i32 = 0;
            for i in 0..n.min(8) {
                let saved = x;
                x = if i < 3 {
                    x.wrapping_mul(3).wrapping_add(1)
                } else if x < 0 {
                    x.wrapping_neg()
                } else {
                    x.wrapping_add(7)
                };
                y = if x > 0 {
                    y.wrapping_add(1).wrapping_add(saved)
                } else {
                    y.wrapping_sub(1).wrapping_sub(saved)
                };
            }
            let expected = Ok(x.wrapping_add(y));
            assert_eq!(run(original.clone(), &[seed, n]), expected);
            assert_eq!(run(optimized.clone(), &[seed, n]), expected);
        }
    }
}

#[test]
fn unary_assignments_preserve_in_place_operands_and_wrapping() {
    for optimized in [false, true] {
        let function = Arc::new(compile(
            "fn f(a: Int32) -> Int32 { var x = a; var i = 0; while i < 1 { x = -x; i = i + 1 }; x }",
            "f",
            optimized,
        ));
        if optimized {
            assert!(function
                .code
                .iter()
                .any(|op| matches!(op, Instruction::Unary { dst, operand, .. } if dst == operand)));
        }
        for value in [i32::MIN, -1, 0, 1, i32::MAX] {
            assert_eq!(run(function.clone(), &[value]), Ok(value.wrapping_neg()));
        }
        let function = Arc::new(compile(
            "fn f(a: Bool) -> Bool { var x = a; var i = 0; while i < 1 { x = !x; i = i + 1 }; x }",
            "f",
            optimized,
        ));
        if optimized {
            assert!(function
                .code
                .iter()
                .any(|op| matches!(op, Instruction::Unary { dst, operand, .. } if dst == operand)));
        }
        for value in [false, true] {
            let frame = Frame::new(function.clone(), [Value::Bool(value)].iter()).unwrap();
            let module = BytecodeModule {
                request_contracts: Default::default(),
                _parallel_charge: None,
                parallel: Default::default(),
                parallel_hosts: Default::default(),
                files: None,
                sources: Default::default(),
                version: crate::runtime::suspension::ModuleId(0),
                task_targets: Default::default(),
                task_entries: Default::default(),
                functions: Default::default(),
                callees: Default::default(),
            };
            assert!(
                matches!(Execution::new(frame, crate::vm::InterpreterLimits::default(), false).poll(&module), Poll::Complete(Value::Bool(actual)) if actual == !value)
            );
        }
    }
}

#[test]
fn scalar_assignments_eliminate_snapshot_and_writeback_copies() {
    let function = compile(
        "fn f(n: Int32) -> Int32 { var x = n; var i = 0; while i < 1 { x = x + x; i = i + 1 }; x }",
        "f",
        true,
    );
    // The initializer and return still cross our deliberately narrow rules.
    // The arithmetic itself must read and write the same mutable slot.
    assert!(function.code.iter().any(|instruction| matches!(
        instruction,
        Instruction::Binary { dst, lhs, rhs, .. } if dst == lhs && lhs == rhs
    )));
    assert_eq!(
        function
            .code
            .iter()
            .filter(|op| matches!(op, Instruction::Copy { .. }))
            .count(),
        2
    );
    let function = Arc::new(function);
    for n in [0, 1, -1, i32::MIN, i32::MAX] {
        assert_eq!(run(function.clone(), &[n]), Ok(n.wrapping_add(n)));
    }
}

#[test]
fn copy_facts_expire_when_sources_change_or_control_flow_merges() {
    let source = r#"
        fn f(seed: Int32, n: Int32) -> Int32 {
            var x = seed
            let before = x
            var y = x
            x = x + 1
            let middle = y
            y = x
            x = x + 1
            var i = 0
            while i < n {
                let saved = x
                var j = 0
                while j < 2 {
                    x = x + y
                    j = j + 1
                }
                y = saved + { x = x + 1; x }
                i = i + 1
            }
            before + middle + x + y
        }
    "#;
    let original = Arc::new(compile(source, "f", false));
    let optimized = Arc::new(compile(source, "f", true));
    for seed in [0, 1, -7, i32::MIN, i32::MAX] {
        for n in [-1, 0, 1, 2, 7] {
            assert_eq!(
                run(original.clone(), &[seed, n]),
                run(optimized.clone(), &[seed, n])
            );
        }
    }
}

#[test]
fn direct_destinations_keep_other_uses_of_the_temporary() {
    let source = r#"
        fn f(seed: Int32) -> Int32 {
            var x = seed
            let calculated = x + 1
            x = calculated
            x = x + 2
            calculated + x
        }
    "#;
    let function = Arc::new(compile(source, "f", true));
    for seed in [0, -9, i32::MIN, i32::MAX] {
        assert_eq!(
            run(function.clone(), &[seed]),
            Ok(seed.wrapping_add(1).wrapping_add(seed.wrapping_add(3)))
        );
    }
}

#[test]
fn optimized_division_keeps_failures_and_signed_wrapping() {
    let source = "fn f(a: Int32, b: Int32) -> Int32 { var x = a; var i = 0; while i < 1 { x = x / b; i = i + 1 }; x }";
    let function = Arc::new(compile(source, "f", true));
    assert_eq!(run(function.clone(), &[i32::MIN, -1]), Ok(i32::MIN));
    assert_eq!(run(function.clone(), &[-7, 2]), Ok(-3));
    assert_eq!(run(function, &[12, 0]), Err(ErrorCode::RuntimeError));
    // A discarded result must still trap; this pass only removes dead copies.
    let function = Arc::new(compile(
        "fn f(divisor: Int32) -> Int32 { 1 / divisor; 42 }",
        "f",
        true,
    ));
    assert_eq!(run(function, &[0]), Err(ErrorCode::RuntimeError));
}

#[test]
fn copy_removal_remaps_branch_entries_and_terminal_targets() {
    let mut function = compile("fn f(seed: Int32) -> Int32 { seed }", "f", false);
    function.code = vec![
        Instruction::Jump(2),
        Instruction::Const {
            dst: 0,
            value: ConstantValue::Int32(99),
        },
        Instruction::Copy { dst: 0, src: 0 },
        Instruction::Jump(4),
        Instruction::Copy { dst: 0, src: 0 },
    ];
    function
        .spans
        .resize(function.code.len(), function.info.span);
    optimize_copies(&mut function);
    assert_eq!(function.code.len(), 3);
    assert!(matches!(function.code[0], Instruction::Jump(2)));
    assert!(matches!(function.code[2], Instruction::Jump(3)));
    assert_eq!(run(Arc::new(function), &[42]), Ok(42));
}

#[test]
fn direct_destinations_do_not_cross_jump_targets() {
    let mut function = compile("fn f(seed: Int32) -> Int32 { var x = seed; x }", "f", false);
    function.code = vec![
        Instruction::Jump(2),
        Instruction::Const {
            dst: 0,
            value: ConstantValue::Int32(99),
        },
        Instruction::Copy { dst: 1, src: 0 },
    ];
    function.result = Some(1);
    function
        .spans
        .resize(function.code.len(), function.info.span);
    optimize_copies(&mut function);
    assert!(matches!(
        function.code[2],
        Instruction::Copy { dst: 1, src: 0 }
    ));
    assert_eq!(run(Arc::new(function), &[42]), Ok(42));
}

#[test]
fn while_kernels_reduce_dispatches_and_match_unoptimized_execution() {
    let source = include_str!("../../../../benches/programs/while.jk");
    for (name, expected) in [
        ("while_sum", 4),
        ("while_recurrence", 6),
        ("while_sequence", 6),
    ] {
        let original = Arc::new(compile(source, name, false));
        let optimized = Arc::new(compile(source, name, true));
        let loop_size = optimized
            .code
            .iter()
            .enumerate()
            .find_map(|(end, instruction)| {
                if let Instruction::Jump(start) = instruction {
                    if *start < end {
                        return Some(end - start + 1);
                    }
                }
                None
            });
        assert_eq!(loop_size, Some(expected), "{name}");
        for seed in [0, 7, -17, i32::MIN, i32::MAX] {
            for n in [-1, 0, 1, 9, 127] {
                assert_eq!(
                    run(original.clone(), &[n, seed]),
                    run(optimized.clone(), &[n, seed]),
                    "{name}"
                );
            }
        }
    }
}

#[test]
fn generated_mutation_sequences_match_unoptimized_execution() {
    // Deterministic, dependency-free differential coverage of aliases, chains,
    // overwrites, saved values and operand-side assignments within one block.
    let mut state = 0x5267_u32;
    for case in 0..96 {
        let mut source = String::from("fn f(seed: Int32) -> Int32 { var a = seed; var b = seed + 1; var c = seed - 1; let saved = a\n");
        for _ in 0..24 {
            state = state.wrapping_mul(1664525).wrapping_add(1013904223);
            source.push_str(match (state >> 16) % 8 {
                0 => "a = b\n",
                1 => "b = a + c\n",
                2 => "c = b + { b = b + 1; b }\n",
                3 => "a = a + { a = c; c }\n",
                4 => "b = c\n",
                5 => "c = c * 3\n",
                6 => "{ let old = a; a = b; b = old }\n",
                _ => "{ let old = b; b = a; c = old + c }\n",
            });
        }
        source.push_str("a + b + c + saved }");
        let original = Arc::new(compile(&source, "f", false));
        let optimized = Arc::new(compile(&source, "f", true));
        for seed in [0, 1, -17, i32::MIN, i32::MAX] {
            assert_eq!(
                run(original.clone(), &[seed]),
                run(optimized.clone(), &[seed]),
                "case={case} seed={seed}\n{source}"
            );
        }
    }
}

#[test]
fn immediate_arithmetic_preserves_order_wrapping_and_division_errors() {
    use crate::parser::ast::BinOp;
    for (symbol, op) in [
        ("+", BinOp::Add),
        ("-", BinOp::Sub),
        ("*", BinOp::Mul),
        ("/", BinOp::Div),
        ("&", BinOp::BitAnd),
        ("|", BinOp::BitOr),
        ("^", BinOp::BitXor),
        ("<<", BinOp::Shl),
        (">>", BinOp::Shr),
    ] {
        for rhs in [i32::MIN, -1, 0, 1, 2, i32::MAX] {
            let source = format!("fn f(a: Int32) -> Int32 {{ a {symbol} 7 }}");
            let mut function = compile(&source, "f", false);
            // Exercise the full i32 immediate range without requiring a new
            // source literal syntax or folding the expression `0 - 1`.
            for instruction in &mut function.code {
                if let Instruction::Const {
                    value: ConstantValue::Int32(value),
                    ..
                } = instruction
                {
                    *value = rhs;
                }
            }
            optimize(&mut function);
            assert!(
                matches!(&function.code[..], [Instruction::BinaryImm { op: actual, rhs: value, .. }] if *actual == op && *value == rhs)
            );
            let function = Arc::new(function);
            for lhs in [i32::MIN, -7, -1, 0, 1, 7, i32::MAX] {
                let expected = match op {
                    BinOp::Add => Ok(lhs.wrapping_add(rhs)),
                    BinOp::Sub => Ok(lhs.wrapping_sub(rhs)),
                    BinOp::Mul => Ok(lhs.wrapping_mul(rhs)),
                    BinOp::Div if rhs == 0 => Err(ErrorCode::RuntimeError),
                    BinOp::Div => Ok(lhs.wrapping_div(rhs)),
                    BinOp::BitAnd => Ok(lhs & rhs),
                    BinOp::BitOr => Ok(lhs | rhs),
                    BinOp::BitXor => Ok(lhs ^ rhs),
                    BinOp::Shl | BinOp::Shr if !(0..32).contains(&rhs) => {
                        Err(ErrorCode::RuntimeError)
                    }
                    BinOp::Shl => Ok(lhs.wrapping_shl(rhs as u32)),
                    BinOp::Shr => Ok(lhs.wrapping_shr(rhs as u32)),
                    _ => unreachable!(),
                };
                assert_eq!(
                    run(function.clone(), &[lhs]),
                    expected,
                    "{lhs} {symbol} {rhs}"
                );
            }
        }
    }
    for (symbol, divide) in [("-", false), ("/", true)] {
        let function = Arc::new(compile(
            &format!("fn f(a: Int32) -> Int32 {{ 7 {symbol} a }}"),
            "f",
            true,
        ));
        for rhs in [-7_i32, -1, 0, 1, 2, i32::MAX] {
            let expected = if divide {
                if rhs == 0 {
                    Err(ErrorCode::RuntimeError)
                } else {
                    Ok(7_i32.wrapping_div(rhs))
                }
            } else {
                Ok(7_i32.wrapping_sub(rhs))
            };
            assert_eq!(run(function.clone(), &[rhs]), expected);
        }
    }
}

#[test]
fn immediate_facts_expire_at_writes_and_control_flow_boundaries() {
    let source = r#"
        fn f(n: Int32) -> Int32 {
            var k = 3
            var x = 10
            var i = 0
            while i < n { x = x + k; k = k + 1; i = i + 1 }
            let saved = k
            k = k + 2
            x = x + k
            x + saved
        }
    "#;
    let original = Arc::new(compile(source, "f", false));
    let optimized = Arc::new(compile(source, "f", true));
    for n in [-1, 0, 1, 7, 100] {
        assert_eq!(run(original.clone(), &[n]), run(optimized.clone(), &[n]));
    }
    // The literal must survive when its only remaining use is the return.
    let function = Arc::new(compile(
        "fn f(a: Int32) -> Int32 { let k = 7; a + k; k }",
        "f",
        true,
    ));
    assert_eq!(run(function, &[123]), Ok(7));
}

#[test]
fn immediate_facts_do_not_cross_calls_or_scope() {
    let source = r#"
        extern fn host() -> Int32
        extern fn pending() @suspends
        fn f(a: Int32) @suspends -> Int32 {
            let k = 7
            host()
            let x = a + k
            let m = 9
            join { pending() }
            x + m
        }
    "#;
    let function = compile(source, "f", true);
    assert!(!function
        .code
        .iter()
        .any(|op| matches!(op, Instruction::BinaryImm { .. })));
}

#[test]
fn slot_compaction_preserves_parameter_positions_and_string_constants() {
    let source = r#"
        fn f(unused: Unit, n: Int32) -> String {
            var i=0
            while i<n { i=i+1; }
            "héllo"
        }
    "#;
    let original = compile(source, "f", false);
    let function = Arc::new(compile(source, "f", true));
    // Owning text keeps cleanup keys stable, so slot compaction is deliberately
    // skipped. Parameter placement and returned bytes must remain correct.
    assert_eq!(function.info.frame_slots, original.info.frame_slots);
    assert_eq!(function.code.len(), function.spans.len());
    let frame = Frame::new(function, [Value::Unit, Value::Int32(4)].iter()).unwrap();
    let module = BytecodeModule {
        request_contracts: Default::default(),
        _parallel_charge: None,
        parallel: Default::default(),
        parallel_hosts: Default::default(),
        files: None,
        sources: Default::default(),
        version: crate::runtime::suspension::ModuleId(0),
        task_targets: Default::default(),
        task_entries: Default::default(),
        functions: Default::default(),
        callees: Default::default(),
    };
    assert!(
        matches!(Execution::new(frame, crate::vm::InterpreterLimits::default(), false).poll(&module), Poll::Complete(Value::String(text)) if &*text == "héllo")
    );
}

fn assert_slot_compaction(
    code: Vec<Instruction>,
    frame_slots: usize,
    compacted_slots: usize,
    callees: Vec<Arc<BytecodeFunction>>,
    expected: i32,
) {
    let mut function = compile("fn f(seed: Int32) -> Int32 { seed }", "f", false);
    function.code = code;
    function
        .spans
        .resize(function.code.len(), function.info.span);
    function.info.frame_slots = frame_slots;
    function.result = Some(0);
    let original = Arc::new(function);
    assert_eq!(
        run_with_callees(original.clone(), &[41], callees.clone()),
        Ok(expected)
    );
    let mut compacted = Arc::try_unwrap(original).ok().unwrap();
    compact_slots(&mut compacted);
    assert_eq!(compacted.info.frame_slots, compacted_slots);
    assert!(compacted_slots < frame_slots);
    // Validate slot bounds before execution, including writes used by frame cleanup.
    let _ = slot_counts(&mut compacted);
    assert_eq!(
        run_with_callees(Arc::new(compacted), &[41], callees),
        Ok(expected)
    );
}

#[test]
fn slot_compaction_remaps_float_destinations() {
    use crate::parser::ast::FloatKind;
    // Slots 1 and 3 are unused, so both the source and destination move.
    assert_slot_compaction(
        vec![
            Instruction::Const {
                dst: 2,
                value: ConstantValue::Float64(81.0),
            },
            Instruction::Float {
                dst: 4,
                src: 2,
                kind: FloatKind::Sqrt,
            },
            Instruction::Convert {
                dst: 0,
                target: crate::Type::Int32,
                operand: 4,
            },
        ],
        5,
        3,
        Vec::new(),
        9,
    );
}

#[test]
fn slot_compaction_remaps_indirect_scalar_results() {
    let callee = Arc::new(compile(
        "fn add(seed: Int32) -> Int32 { seed + 1 }",
        "add",
        false,
    ));
    assert_slot_compaction(
        vec![
            Instruction::Const {
                dst: 2,
                value: ConstantValue::Function(0),
            },
            Instruction::IndirectCall(Box::new(crate::backends::interp::IndirectCall {
                callee: 2,
                args: vec![Some(0)],
                result: Some(4),
                results: Vec::new(),
            })),
            Instruction::Copy { dst: 0, src: 4 },
        ],
        5,
        3,
        vec![callee],
        42,
    );
}

#[test]
fn slot_compaction_remaps_indirect_aggregate_results() {
    let types = TypeRegistry::default().with_prelude(false);
    let ast = types
        .resolve_aliases(
            &crate::parser::parse(
                "fn pair(seed: Int32) -> (Int32, Int32) { (seed + 1, seed + 2) }",
            )
            .unwrap(),
        )
        .unwrap();
    let plan = ModulePlan::with_import_layouts_and_types(&ast, &HashMap::new(), &types).unwrap();
    let callee = Arc::new(
        lower_unoptimized(
            &plan.functions["pair"],
            &plan.bodies["pair"],
            &HashMap::from([("pair".to_owned(), 0)]),
            &mut HashMap::new(),
            &mut Default::default(),
            &HashMap::new(),
        )
        .unwrap(),
    );
    assert_slot_compaction(
        vec![
            Instruction::Const {
                dst: 2,
                value: ConstantValue::Function(0),
            },
            Instruction::IndirectCall(Box::new(crate::backends::interp::IndirectCall {
                callee: 2,
                args: vec![Some(0)],
                result: None,
                results: vec![4, 6],
            })),
            Instruction::Binary {
                dst: 0,
                op: crate::parser::ast::BinOp::Add,
                lhs: 4,
                rhs: 6,
            },
        ],
        7,
        4,
        vec![callee],
        85,
    );
}

#[test]
fn slot_compaction_remaps_dyn_copy_destinations() {
    let callee = Arc::new(compile(
        "fn add(seed: Int32) -> Int32 { seed + 1 }",
        "add",
        false,
    ));
    let signature = callee.info.signature.clone();
    let table = Arc::new(crate::backends::interp::DynMethodTable {
        entries: vec![(0, signature.clone(), false)],
    });
    assert_slot_compaction(
        vec![
            Instruction::Const {
                dst: 2,
                value: ConstantValue::DynTable(table),
            },
            Instruction::DynCopy {
                lanes: vec![(4, 0), (6, 2)],
            },
            Instruction::DynMethod {
                dst: 0,
                table: 6,
                method: 0,
                signature,
                suspends: false,
            },
            Instruction::IndirectCall(Box::new(crate::backends::interp::IndirectCall {
                callee: 0,
                args: vec![Some(4)],
                result: Some(0),
                results: Vec::new(),
            })),
        ],
        7,
        4,
        vec![callee],
        42,
    );
}

#[test]
fn slot_compaction_remaps_dyn_method_destinations() {
    let callee = Arc::new(compile(
        "fn add(seed: Int32) -> Int32 { seed + 1 }",
        "add",
        false,
    ));
    let signature = callee.info.signature.clone();
    let table = Arc::new(crate::backends::interp::DynMethodTable {
        entries: vec![(0, signature.clone(), false)],
    });
    assert_slot_compaction(
        vec![
            Instruction::Const {
                dst: 2,
                value: ConstantValue::DynTable(table),
            },
            Instruction::DynMethod {
                dst: 4,
                table: 2,
                method: 0,
                signature,
                suspends: false,
            },
            Instruction::IndirectCall(Box::new(crate::backends::interp::IndirectCall {
                callee: 4,
                args: vec![Some(0)],
                result: Some(0),
                results: Vec::new(),
            })),
        ],
        5,
        3,
        vec![callee],
        42,
    );
}

#[test]
fn record_result_liveness_and_remapping_match_unoptimized_execution() {
    let types = TypeRegistry::default().with_prelude(false);
    let ast = types
        .resolve_aliases(
            &crate::parser::parse(include_str!("../../../../tests/fixtures/records.jk")).unwrap(),
        )
        .unwrap();
    let plan = ModulePlan::with_import_layouts_and_types(&ast, &HashMap::new(), &types).unwrap();
    let mut names: Vec<_> = plan.bodies.keys().cloned().collect();
    names.sort();
    let ids = names
        .iter()
        .enumerate()
        .map(|(id, name)| (name.clone(), id))
        .collect();
    for optimized in [false, true] {
        let lower = if optimized {
            lower_function
        } else {
            lower_unoptimized
        };
        let functions: HashMap<_, _> = names
            .iter()
            .map(|name| {
                (
                    name.clone(),
                    Arc::new(
                        lower(
                            &plan.functions[name],
                            &plan.bodies[name],
                            &ids,
                            &mut HashMap::new(),
                            &mut Default::default(),
                            &HashMap::new(),
                        )
                        .unwrap(),
                    ),
                )
            })
            .collect();
        let module = BytecodeModule {
            request_contracts: Default::default(),
            _parallel_charge: None,
            parallel: Default::default(),
            parallel_hosts: Default::default(),
            files: None,
            sources: Default::default(),
            version: crate::runtime::suspension::ModuleId(0),
            task_targets: Default::default(),
            task_entries: Default::default(),
            callees: names
                .iter()
                .map(|name| crate::backends::interp::Callee::User(functions[name].clone()))
                .collect(),
            functions: functions.into(),
        };
        let actual = crate::backends::interp::call_sync(
            &module,
            "compute",
            &[],
            crate::vm::InterpreterLimits::default(),
        )
        .unwrap();
        assert!(
            matches!(actual, Value::Int32(87915)),
            "optimized={optimized}"
        );
    }
}

#[test]
fn enum_result_liveness_and_remapping_match_unoptimized_execution() {
    let types = TypeRegistry::default().with_prelude(false);
    let ast = types
        .resolve_aliases(
            &crate::parser::parse(include_str!("../../../../tests/fixtures/enums.jk")).unwrap(),
        )
        .unwrap();
    let plan = ModulePlan::with_import_layouts_and_types(&ast, &HashMap::new(), &types).unwrap();
    let mut names: Vec<_> = plan.bodies.keys().cloned().collect();
    names.sort();
    let ids = names
        .iter()
        .enumerate()
        .map(|(id, name)| (name.clone(), id))
        .collect();
    for optimized in [false, true] {
        let lower = if optimized {
            lower_function
        } else {
            lower_unoptimized
        };
        let functions: HashMap<_, _> = names
            .iter()
            .map(|name| {
                (
                    name.clone(),
                    Arc::new(
                        lower(
                            &plan.functions[name],
                            &plan.bodies[name],
                            &ids,
                            &mut HashMap::new(),
                            &mut Default::default(),
                            &HashMap::new(),
                        )
                        .unwrap(),
                    ),
                )
            })
            .collect();
        let module = BytecodeModule {
            request_contracts: Default::default(),
            _parallel_charge: None,
            parallel: Default::default(),
            parallel_hosts: Default::default(),
            files: None,
            sources: Default::default(),
            version: crate::runtime::suspension::ModuleId(0),
            task_targets: Default::default(),
            task_entries: Default::default(),
            callees: names
                .iter()
                .map(|name| crate::backends::interp::Callee::User(functions[name].clone()))
                .collect(),
            functions: functions.into(),
        };
        let actual = crate::backends::interp::call_sync(
            &module,
            "compute",
            &[],
            crate::vm::InterpreterLimits::default(),
        )
        .unwrap();
        assert!(
            matches!(actual, Value::Int32(2498)),
            "optimized={optimized}"
        );
    }
}

#[test]
fn tuple_result_liveness_and_remapping_match_unoptimized_execution() {
    let types = TypeRegistry::default().with_prelude(false);
    let ast = types
        .resolve_aliases(
            &crate::parser::parse(include_str!("../../../../tests/fixtures/tuples.jk")).unwrap(),
        )
        .unwrap();
    let plan = ModulePlan::with_import_layouts_and_types(&ast, &HashMap::new(), &types).unwrap();
    let mut names: Vec<_> = plan.bodies.keys().cloned().collect();
    names.sort();
    let ids = names
        .iter()
        .enumerate()
        .map(|(id, name)| (name.clone(), id))
        .collect();
    for optimized in [false, true] {
        let lower = if optimized {
            lower_function
        } else {
            lower_unoptimized
        };
        let functions: HashMap<_, _> = names
            .iter()
            .map(|name| {
                (
                    name.clone(),
                    Arc::new(
                        lower(
                            &plan.functions[name],
                            &plan.bodies[name],
                            &ids,
                            &mut HashMap::new(),
                            &mut Default::default(),
                            &HashMap::new(),
                        )
                        .unwrap(),
                    ),
                )
            })
            .collect();
        let module = BytecodeModule {
            request_contracts: Default::default(),
            _parallel_charge: None,
            parallel: Default::default(),
            parallel_hosts: Default::default(),
            files: None,
            sources: Default::default(),
            version: crate::runtime::suspension::ModuleId(0),
            task_targets: Default::default(),
            task_entries: Default::default(),
            callees: names
                .iter()
                .map(|name| crate::backends::interp::Callee::User(functions[name].clone()))
                .collect(),
            functions: functions.into(),
        };
        let actual = crate::backends::interp::call_sync(
            &module,
            "compute",
            &[],
            crate::vm::InterpreterLimits::default(),
        )
        .unwrap();
        assert!(
            matches!(actual, Value::Int32(22813)),
            "optimized={optimized}"
        );
    }
}

#[test]
fn integer_aggregates_and_comparison_fusion_match_unoptimized_execution() {
    for source in [
        include_str!("../../../../tests/fixtures/int64.jk"),
        include_str!("../../../../tests/fixtures/unsigned.jk"),
        include_str!("../../../../tests/fixtures/bitwise.jk"),
        include_str!("../../../../tests/fixtures/conversions.jk"),
        include_str!("../../../../tests/fixtures/generics.jk"),
        include_str!("../../../../tests/fixtures/generic_enums.jk"),
    ] {
        let types = TypeRegistry::default().with_prelude(false);
        let ast = types
            .resolve_aliases(&crate::parser::parse(source).unwrap())
            .unwrap();
        let plan =
            ModulePlan::with_import_layouts_and_types(&ast, &HashMap::new(), &types).unwrap();
        let mut names: Vec<_> = plan.bodies.keys().cloned().collect();
        names.sort();
        let ids = names
            .iter()
            .enumerate()
            .map(|(id, name)| (name.clone(), id))
            .collect();
        for optimized in [false, true] {
            let lower = if optimized {
                lower_function
            } else {
                lower_unoptimized
            };
            let functions: HashMap<_, _> = names
                .iter()
                .map(|name| {
                    (
                        name.clone(),
                        Arc::new(
                            lower(
                                &plan.functions[name],
                                &plan.bodies[name],
                                &ids,
                                &mut HashMap::new(),
                                &mut Default::default(),
                                &HashMap::new(),
                            )
                            .unwrap(),
                        ),
                    )
                })
                .collect();
            let module = BytecodeModule {
                request_contracts: Default::default(),
                _parallel_charge: None,
                parallel: Default::default(),
                parallel_hosts: Default::default(),
                files: None,
                sources: Default::default(),
                version: crate::runtime::suspension::ModuleId(0),
                task_targets: Default::default(),
                task_entries: Default::default(),
                callees: names
                    .iter()
                    .map(|name| crate::backends::interp::Callee::User(functions[name].clone()))
                    .collect(),
                functions: functions.into(),
            };
            let actual = crate::backends::interp::call_sync(
                &module,
                "check",
                &[],
                crate::vm::InterpreterLimits::default(),
            )
            .unwrap();
            assert!(matches!(actual, Value::Int32(42)), "optimized={optimized}");
        }
    }
}

#[test]
fn integer_conversion_in_place_updates_preserve_source_tags_and_snapshots() {
    let source = r#"
        fn f(n: Int32) -> Int32 {
            var value = n; var wide: Int64 = 0; var i = 0
            while i < 4 {
                let saved = int64(value)
                value = int32(int64(value) + 4294967297)
                wide = int64(uint32(value))
                i = i + 1
                if i == 4 { return value ^ int32(saved) ^ int32(wide) }
            }
            value
        }
    "#;
    for optimized in [false, true] {
        let function = Arc::new(compile(source, "f", optimized));
        for n in [i32::MIN, -1, 0, 1, i32::MAX] {
            assert_eq!(run(function.clone(), &[n]), Ok(n.wrapping_add(3)));
        }
    }
}

#[test]
fn method_receivers_and_constant_values_match_unoptimized_execution() {
    let types = TypeRegistry::default().with_prelude(false);
    let ast = types
        .resolve_aliases(
            &crate::parser::parse(include_str!("../../../../tests/fixtures/methods.jk")).unwrap(),
        )
        .unwrap();
    let plan = ModulePlan::with_import_layouts_and_types(&ast, &HashMap::new(), &types).unwrap();
    let mut names: Vec<_> = plan.bodies.keys().cloned().collect();
    names.sort();
    let ids = names
        .iter()
        .enumerate()
        .map(|(id, name)| (name.clone(), id))
        .collect();
    for optimized in [false, true] {
        let lower = if optimized {
            lower_function
        } else {
            lower_unoptimized
        };
        let functions: HashMap<_, _> = names
            .iter()
            .map(|name| {
                (
                    name.clone(),
                    Arc::new(
                        lower(
                            &plan.functions[name],
                            &plan.bodies[name],
                            &ids,
                            &mut HashMap::new(),
                            &mut Default::default(),
                            &HashMap::new(),
                        )
                        .unwrap(),
                    ),
                )
            })
            .collect();
        let module = BytecodeModule {
            request_contracts: Default::default(),
            _parallel_charge: None,
            parallel: Default::default(),
            parallel_hosts: Default::default(),
            files: None,
            sources: Default::default(),
            version: crate::runtime::suspension::ModuleId(0),
            task_targets: Default::default(),
            task_entries: Default::default(),
            callees: names
                .iter()
                .map(|name| crate::backends::interp::Callee::User(functions[name].clone()))
                .collect(),
            functions: functions.into(),
        };
        let actual = crate::backends::interp::call_sync(
            &module,
            "check",
            &[],
            crate::vm::InterpreterLimits::default(),
        )
        .unwrap();
        assert!(matches!(actual, Value::Int32(42)), "optimized={optimized}");
    }
}
