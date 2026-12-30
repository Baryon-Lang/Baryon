//! Line tables: each function's subprogram, each instruction's location, and the C `main`'s.

use super::{Database, Module, binary, no_names, no_structs, primitive, sources, symbol_of};
use crate::debug::FRAME;
use mir::BinaryOperator;
use types::{Float, Primitive};

/// With debug information on, `define` names the function's subprogram and asks for an unwind
/// table, so a backtrace can walk through it, every instruction written from a statement
/// carries its line and column, and the metadata closes the module.
/// The C `main` gets an artificial subprogram, so `main` inlined into it keeps its lines.
#[test]
fn instructions_carry_their_source_location() {
    let database = Database::default();
    let f64 = primitive(&database, Primitive::Float(Float::F64));
    let body = binary(f64, f64, BinaryOperator::Multiply);
    let symbol = symbol_of(&database);
    let sources = sources();
    let mut module = Module::new(&database, &sources, &no_structs, &no_names, &symbol);
    module.debug_info("/home/ada/heat");
    module.define("scale", &body, &[]).unwrap();
    module.entry("scale", &[]).unwrap();
    let location = "!DILocation(line: 1, column: 1, scope: !3)";
    let file = "!DIFile(filename: \"heat.byn\", directory: \"/home/ada/heat\")";
    assert_eq!(
        module.finish(),
        format!(
            "\
define double @scale(double %a1, double %a2) {FRAME} !dbg !3 {{
start:
  br label %bb0
bb0:
  %t0 = fmul double %a1, %a2, !dbg {location}
  ret double %t0, !dbg {location}
}}

define i32 @main() {FRAME} !dbg !4 {{
start:
  call void @baryon_rt_start(), !dbg !DILocation(line: 0, scope: !4)
  call void @scale(), !dbg !DILocation(line: 0, scope: !4)
  call void @baryon_rt_flush(), !dbg !DILocation(line: 0, scope: !4)
  ret i32 0, !dbg !DILocation(line: 0, scope: !4)
}}

declare void @baryon_rt_flush() nounwind
declare void @baryon_rt_start() nounwind

!llvm.dbg.cu = !{{!0}}
!llvm.module.flags = !{{!1, !2}}
!0 = distinct !DICompileUnit(language: DW_LANG_Python, file: {file}, producer: \"baryon\", \
isOptimized: true, runtimeVersion: 0, emissionKind: LineTablesOnly)
!1 = !{{i32 7, !\"Dwarf Version\", i32 4}}
!2 = !{{i32 2, !\"Debug Info Version\", i32 3}}
!3 = distinct !DISubprogram(name: \"scale\", scope: {file}, file: {file}, line: 1, \
type: !DISubroutineType(types: !{{}}), scopeLine: 1, spFlags: DISPFlagDefinition | \
DISPFlagOptimized, unit: !0)
!4 = distinct !DISubprogram(name: \"main\", scope: {file}, file: {file}, line: 0, \
type: !DISubroutineType(types: !{{}}), scopeLine: 0, flags: DIFlagArtificial, \
spFlags: DISPFlagDefinition | DISPFlagOptimized, unit: !0)
"
        )
    );
}

/// A function that holds a loop's copy for arrays of unit stride asks LLVM to copy it into its
/// callers only when it counts less than 150 (roadmap 2.68); any other says nothing about it.
#[test]
fn a_function_with_unit_stride_copies_is_inlined_less_readily() {
    let database = Database::default();
    let f64 = primitive(&database, Primitive::Float(Float::F64));
    let mut body = binary(f64, f64, BinaryOperator::Multiply);
    let symbol = symbol_of(&database);
    let sources = sources();
    let mut module = Module::new(&database, &sources, &no_structs, &no_names, &symbol);
    module.debug_info("/home/ada/heat");
    module.define("plain", &body, &[]).unwrap();
    body.unit_strides
        .push((mir::BlockId::new(0), mir::Local::new(1).into()));
    module.define("strided", &body, &[]).unwrap();
    let text = module.finish();
    let arguments = "(double %a1, double %a2)";
    let limit = "\"function-inline-threshold\"=\"150\"";
    assert!(text.contains(&format!("@plain{arguments} {FRAME} !dbg !3 {{")));
    assert!(text.contains(&format!("@strided{arguments} {FRAME} {limit} !dbg !4 {{")));
}
