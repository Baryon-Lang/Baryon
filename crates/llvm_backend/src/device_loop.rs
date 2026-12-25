//! `prange` loops that run on a GPU (decisions 0093 and 0099). The application compiles the
//! loop's body as a kernel, with a backend of its own, and gives it to [`Module::kernels`] as a
//! [`DeviceKernel`]; this module writes the host's side:
//!
//! - the kernel's instructions become a constant of the program;
//! - each argument is copied to its place in a block of memory on the stack, an array's header by
//!   value, and the handles of the arrays the arguments hold are collected;
//! - one call of `baryon_rt_gpu_run` sends the block, runs every iteration and waits;
//! - its answer picks what follows: each reduction's result is combined with the variable's value
//!   before the loop, the error edge is taken, or the check that failed panics with the message
//!   and the source line it has on the host.
//!
//! A loop with no iterations runs nothing and touches no device.

use crate::complex::{Parts, part_llvm};
use crate::function::{Function, block_label};
use crate::panic::Failure;
use crate::parallel::Reduced;
use crate::{Module, Unsupported};
use mir::{Argument, BlockId, Body, Check, ErrorEdge, Operand, Reduction, ReductionOperator};
use source::Span;
use types::{Type, TypeKind};

/// The body of a `prange` loop that runs on a device, compiled for it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DeviceKernel<'db> {
    /// The kernel's instructions, as the runtime hands them to the driver.
    pub words: Vec<u32>,
    /// How many consecutive iterations one group of threads computes.
    pub group: u32,
    /// Where each argument of the loop starts in the block of arguments, in bytes; `None` for
    /// an argument that holds nothing.
    pub arguments: Vec<Option<u64>>,
    /// The size of the block of arguments in bytes, a multiple of 8, with the tables at its end.
    pub size: u64,
    /// The constants the kernel looks up, which fill the last words of the block.
    pub tables: Vec<u64>,
    /// What can fail in the body, each at the position the kernel reports it by.
    pub checks: Vec<DeviceCheck<'db>>,
}

/// Something that can fail in a loop on a device.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DeviceCheck<'db> {
    /// What fails.
    pub failure: DeviceFailure<'db>,
    /// The source the panic names.
    pub span: Span,
}

/// What fails in a loop on a device.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum DeviceFailure<'db> {
    /// A check of the body. The kernel reports the values of its
    /// [`operands`](mir::Check::operands), in order.
    Check(Check<'db>),
    /// A number converted to this type does not fit in it.
    Conversion(Type<'db>),
}

/// Why the body of a loop cannot run on a device.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct KernelError {
    /// The reason, as a sentence.
    pub message: String,
    /// The statement at fault, in the loop or in a function it calls, when one is.
    pub span: Option<Span>,
}

/// Compiles the outlined body of a loop, whose reductions combine by these operators, for a
/// device; or says why it cannot.
pub type CompileKernel<'a, 'db> =
    dyn Fn(&Body<'db>, &[ReductionOperator]) -> Result<DeviceKernel<'db>, KernelError> + 'a;

/// The callback a module without [`Module::kernels`] uses: no loop can run on a device.
pub(crate) fn none<'db>(
    _: &Body<'db>,
    _: &[ReductionOperator],
) -> Result<DeviceKernel<'db>, KernelError> {
    Err(KernelError {
        message: "this build has no compiler for loops on a GPU".to_owned(),
        span: None,
    })
}

/// How many values a failed check reports.
const VALUES: usize = 3;

/// The LLVM type of what the runtime writes when a check failed: its position, and its values.
const FAILED: &str = "{ i64, [3 x i64] }";

/// The runtime's function that runs a kernel.
const RUN: &str = "declare zeroext i8 @baryon_rt_gpu_run(ptr, ptr, i64, i64, ptr, i64, ptr, ptr, \
                   ptr) nounwind";

impl<'a, 'db> Module<'a, 'db> {
    /// Compiles the body of each `prange` loop that runs on a device with `compile` (decision
    /// 0093). Without it, a function with such a loop is [`Unsupported`]. Call it before
    /// [`define`](Self::define).
    ///
    /// ```
    /// # #[salsa::db]
    /// # #[derive(Clone, Default)]
    /// # struct Database { storage: salsa::Storage<Self> }
    /// # #[salsa::db]
    /// # impl salsa::Database for Database {}
    /// # #[salsa::db]
    /// # impl database::Db for Database {
    /// #     fn parse(&self, _: database::File) -> &database::ParsedFile { unreachable!() }
    /// #     fn resolve(&self, _: database::Package, _: database::File) -> &database::Resolution {
    /// #         unreachable!()
    /// #     }
    /// # }
    /// let database = Database::default();
    /// let sources = source::SourceMap::new();
    /// let declared = |_: &types::Nominal<'_>| types::Declared::Struct(Vec::new());
    /// let symbol = |_: &types::Item<'_>, _: &[types::Type<'_>]| String::new();
    /// let names = |_: &types::Nominal<'_>| llvm_backend::ClassNames::default();
    /// let compile = |_: &mir::Body<'_>, _: &[mir::ReductionOperator]| {
    ///     Err(llvm_backend::KernelError { message: "no GPU".to_owned(), span: None })
    /// };
    /// let mut module =
    ///     llvm_backend::Module::new(&database, &sources, &declared, &names, &symbol);
    /// module.kernels(&compile);
    /// assert!(!module.finish().contains("baryon_rt_gpu_run"));
    /// ```
    pub fn kernels(&mut self, compile: &'a CompileKernel<'a, 'db>) {
        self.types.compile = compile;
    }
}

impl<'db> Function<'_, '_, 'db> {
    /// Writes a `prange` loop that runs on a device: the outlined body `index`, run `count` times
    /// with `arguments`, reducing into `reductions`, then a jump to `target`, or to `edge`'s
    /// block with the `DeviceError` in its local.
    pub(crate) fn device_loop(
        &mut self,
        index: u32,
        count: &Operand<'db>,
        arguments: &[Argument<'db>],
        reductions: &[Reduction],
        (target, edge): (BlockId, &ErrorEdge),
    ) -> Result<(), Unsupported> {
        let outlined = self
            .body
            .outlined
            .get(index as usize)
            .ok_or_else(|| Unsupported::new("a `prange` loop whose body is missing"))?;
        let operators: Vec<ReductionOperator> = reductions
            .iter()
            .map(|reduction| reduction.operator)
            .collect();
        let kernel = (self.types.compile)(outlined, &operators).map_err(Unsupported::kernel)?;
        let reduced = self.reductions(reductions)?;
        let (count, _) = self.value(count)?;
        let start = self.fresh_block();
        let some = self.emit(&format!("icmp sgt i64 {count}, 0"));
        self.line(&format!(
            "br i1 {some}, label %{start}, label %{}",
            block_label(target)
        ));
        self.line_label(&start);
        // A kernel reduces a complex number as two numbers, its parts.
        let numbers = reduced.iter().map(Reduced::numbers).sum();
        let constant = self.kernel_constant(&kernel, numbers);
        let words = kernel.size / 8;
        let block = self.slot(&format!("[{words} x i64]"));
        let handles = self.store_block(&block, &kernel, arguments)?;
        self.store_tables(&block, &kernel);
        let (handles, handle_count) = self.store_handles(&handles)?;
        let results = self.slot(&format!("[{numbers} x i64]"));
        let failed = self.slot(FAILED);
        let (raised, _) = self.place(&edge.error.into())?;
        self.declare("baryon_rt_gpu_run", RUN);
        let answer = self.emit(&format!(
            "call zeroext i8 @baryon_rt_gpu_run(ptr {constant}, ptr {block}, i64 {words}, \
             i64 {count}, ptr {handles}, i64 {handle_count}, ptr {results}, ptr {failed}, \
             ptr {raised})"
        ));
        let [finished, panicked] = std::array::from_fn(|_| self.fresh_block());
        self.line(&format!(
            "switch i8 {answer}, label %{finished} [ i8 1, label %{} i8 2, label %{panicked} ]",
            block_label(edge.target)
        ));
        self.line_label(&panicked);
        self.device_panic(&failed, &kernel.checks)?;
        self.line_label(&finished);
        let mut position = 0;
        for reduction in &reduced {
            let result = self.device_result(reduction, &results, position);
            self.combine_result(reduction, &result)?;
            position += reduction.numbers();
        }
        self.line(&format!("br label %{}", block_label(target)));
        Ok(())
    }

    /// The value a kernel gave for `reduction`, whose first number is at `position` of `results`.
    fn device_result(
        &mut self,
        reduction: &Reduced<'db>,
        results: &str,
        position: usize,
    ) -> String {
        let load = |function: &mut Self, position: usize, llvm: &str| {
            let address = function.emit(&format!(
                "getelementptr inbounds i64, ptr {results}, i64 {position}"
            ));
            function.emit(&format!("load {llvm}, ptr {address}"))
        };
        let Some(part) = reduction.part else {
            return load(self, position, &reduction.llvm);
        };
        let [real, imaginary] =
            [position, position + 1].map(|position| load(self, position, part_llvm(part)));
        self.complex_value(part, &Parts { real, imaginary })
    }

    /// The constant the runtime takes a kernel by: `{ ptr words, i64 length, i32 group,
    /// i32 reductions }`.
    fn kernel_constant(&mut self, kernel: &DeviceKernel<'db>, reductions: usize) -> String {
        let words: Vec<String> = kernel.words.iter().map(u32::to_string).collect();
        let words = self.constants.table("i32", &words);
        self.constants
            .kernel(&words, kernel.words.len(), kernel.group, reductions)
    }

    /// Copies each of `arguments` to its place in `block`, and returns the runtime's handle of
    /// each device array they hold.
    fn store_block(
        &mut self,
        block: &str,
        kernel: &DeviceKernel<'db>,
        arguments: &[Argument<'db>],
    ) -> Result<Vec<String>, Unsupported> {
        let mut handles = Vec::new();
        for (argument, offset) in arguments.iter().zip(&kernel.arguments) {
            let Some(offset) = offset else {
                continue;
            };
            let slot = self.emit(&format!(
                "getelementptr inbounds i8, ptr {block}, i64 {offset}"
            ));
            let (address, ty) = match argument {
                Argument::Borrow(place) | Argument::InOut(place) | Argument::Spread(place) => {
                    self.place(place)?
                }
                Argument::Owned(operand) => {
                    let (value, ty) = self.value(operand)?;
                    let llvm = self.types.value(ty)?;
                    self.line(&format!("store {llvm} {value}, ptr {slot}"));
                    continue;
                }
            };
            let layout = types::layout(self.types.db, ty, self.types.declared)
                .map_err(|_| self.types.unsupported(ty))?;
            self.copy_memory(&slot, &address, (layout.size(), layout.align()));
            self.handles(&address, ty, &mut handles)?;
        }
        Ok(handles)
    }

    /// Copies the kernel's tables of constants to the end of `block`.
    fn store_tables(&mut self, block: &str, kernel: &DeviceKernel<'db>) {
        if kernel.tables.is_empty() {
            return;
        }
        let bytes = kernel.tables.len() as u64 * 8;
        let words: Vec<String> = kernel.tables.iter().map(u64::to_string).collect();
        let table = self.constants.table("i64", &words);
        let start = kernel.size - bytes;
        let end = self.emit(&format!(
            "getelementptr inbounds i8, ptr {block}, i64 {start}"
        ));
        self.copy_memory(&end, &table, (bytes, 8));
    }

    /// Copies `size` bytes from the address `from` to `to`, both aligned to `align`.
    fn copy_memory(&mut self, to: &str, from: &str, (size, align): (u64, u64)) {
        self.declare(
            "llvm.memcpy.p0.p0.i64",
            "declare void @llvm.memcpy.p0.p0.i64(ptr, ptr, i64, i1)",
        );
        self.line(&format!(
            "call void @llvm.memcpy.p0.p0.i64(ptr align {align} {to}, ptr align {align} {from}, \
             i64 {size}, i1 false)"
        ));
    }

    /// Adds to `handles` the handle of each device array in the value of type `ty` at `address`.
    fn handles(
        &mut self,
        address: &str,
        ty: Type<'db>,
        handles: &mut Vec<String>,
    ) -> Result<(), Unsupported> {
        match ty.kind(self.types.db) {
            TypeKind::DeviceArray { .. } => {
                handles.push(self.emit(&format!("load ptr, ptr {address}")));
            }
            TypeKind::Tuple(_) | TypeKind::Struct(_) => {
                let container = self.types.value(ty)?;
                let mut position = 0;
                while let Ok(field) = self.types.field(ty, position) {
                    if self.owns_memory(field) {
                        let at = self.emit(&format!(
                            "getelementptr inbounds {container}, ptr {address}, i32 0, \
                             i32 {position}"
                        ));
                        self.handles(&at, field, handles)?;
                    }
                    position += 1;
                }
            }
            _ => {}
        }
        Ok(())
    }

    /// Stores `handles` one after the other, and returns where, and how many there are.
    fn store_handles(&mut self, handles: &[String]) -> Result<(String, usize), Unsupported> {
        if handles.is_empty() {
            return Err(Unsupported::new("a loop on a GPU that is given no array"));
        }
        let list = self.slot(&format!("[{} x ptr]", handles.len()));
        for (position, handle) in handles.iter().enumerate() {
            let slot = self.emit(&format!(
                "getelementptr inbounds ptr, ptr {list}, i64 {position}"
            ));
            self.line(&format!("store ptr {handle}, ptr {slot}"));
        }
        Ok((list, handles.len()))
    }

    /// Ends the block with the panic of the one of `checks` that the runtime wrote to `failed`.
    fn device_panic(
        &mut self,
        failed: &str,
        checks: &[DeviceCheck<'db>],
    ) -> Result<(), Unsupported> {
        let check = self.emit(&format!("load i64, ptr {failed}"));
        let mut values = Vec::with_capacity(VALUES);
        for position in 0..VALUES {
            let field = self.emit(&format!(
                "getelementptr inbounds {FAILED}, ptr {failed}, i32 0, i32 1, i32 {position}"
            ));
            values.push(self.emit(&format!("load i64, ptr {field}")));
        }
        let mut cases = Vec::with_capacity(checks.len());
        for (position, check) in checks.iter().enumerate() {
            let failure = self.device_failure(check, &values)?;
            let block = self.failure_block_at(&failure, check.span);
            cases.push(format!("i64 {position}, label %{block}"));
        }
        let unknown = self.fresh_block();
        self.line(&format!(
            "switch i64 {check}, label %{unknown} [ {} ]",
            cases.join(" ")
        ));
        self.line_label(&unknown);
        self.line("unreachable");
        Ok(())
    }

    /// The failure `check` reports, with the numbers its message names in `values`.
    fn device_failure(
        &mut self,
        check: &DeviceCheck<'db>,
        values: &[String],
    ) -> Result<Failure, Unsupported> {
        let written = match &check.failure {
            DeviceFailure::Check(written) => written,
            DeviceFailure::Conversion(to) => return Ok(self.lost_value(*to)),
        };
        let value = |position: usize| values[position].clone();
        Ok(match *written {
            Check::IndexInBounds { dimension, .. } => Failure::Index {
                index: value(0),
                dimension,
                length: value(1),
            },
            Check::SliceInBounds { dimension, .. } => Failure::Slice {
                start: value(0),
                stop: value(1),
                dimension,
                length: value(2),
            },
            Check::SameLength { dimension, .. } => Failure::Length {
                dimension,
                expected: value(0),
                found: value(1),
            },
            Check::ReshapeSize { .. } => Failure::Reshape {
                size: value(0),
                elements: value(1),
            },
            Check::UnpackLength { expected, .. } => Failure::Unpack {
                expected,
                found: value(0),
            },
            Check::SteppedSliceLength { .. } => Failure::SteppedSlice {
                expected: value(0),
                found: value(1),
            },
            Check::NonNegativeExponent { .. } => Failure::Exponent { exponent: value(0) },
            _ => {
                // The rest name no value, but quote the source they are written in.
                let span = std::mem::replace(&mut self.span, check.span);
                let failure = self.failure(written);
                self.span = span;
                failure?
            }
        })
    }
}
