//! Loops that run on a GPU (decision 0093): the `spirv_backend` crate compiles the body of each
//! as a kernel, and the `llvm_backend` crate writes the call that runs it. Neither knows the
//! other, so this module hands one's result to the other.

use super::gpu_math;
use super::queries::{Ready, Settings, Wanted, ready_body};
use database::Package;
use llvm_backend::{DeviceCheck, DeviceFailure, DeviceKernel, KernelError};
use mir::{Body, ReductionOperator, TerminatorKind};
use types::{Declared, Item, Nominal, Type, TypeDb};

/// Whether a loop of `body` runs on a GPU.
pub(super) fn has_device_loop(body: &Body<'_>) -> bool {
    body.blocks.iter().any(|block| {
        matches!(
            block.terminator.kind,
            TerminatorKind::ParallelFor {
                device: Some(_),
                ..
            }
        )
    })
}

/// Compiles `body`, the body of one iteration, whose reductions combine by `reductions`, for a
/// GPU. The error says what in it a GPU cannot do, and where.
pub(super) fn compile<'db>(
    db: &'db dyn TypeDb,
    settings: Settings<'db>,
    declared: &dyn Fn(&Nominal<'db>) -> Declared<'db>,
    body: &Body<'db>,
    reductions: &[ReductionOperator],
) -> Result<DeviceKernel<'db>, KernelError> {
    let package: Package = *settings.package(db);
    let program = spirv_backend::Program {
        declared,
        destructor: &|nominal| checker::destructor(db, package, nominal).is_some(),
        function: &|item: Item<'db>, arguments: &[Type<'db>]| {
            if checker::is_builtin(db, item.file(db), item.name(db)) {
                return None;
            }
            match ready_body(db, settings, Wanted::new(db, item, arguments.to_vec())) {
                Ready::Body(body) => Some(body),
                Ready::Errors(_) => None,
            }
        },
        math: &|function| gpu_math::function(db, package, function),
        wraps: *settings.wraps(db),
    };
    let kernel = spirv_backend::kernel(db, &spirv_backend::Loop { body, reductions }, &program)
        .map_err(|unsupported| KernelError {
            message: unsupported.to_string(),
            span: unsupported.span(),
        })?;
    let checks = kernel
        .checks
        .into_iter()
        .map(|check| DeviceCheck {
            failure: match check.failure {
                spirv_backend::Failure::Check(check) => DeviceFailure::Check(check),
                spirv_backend::Failure::Conversion(to) => DeviceFailure::Conversion(to),
            },
            span: check.span,
        })
        .collect();
    Ok(DeviceKernel {
        words: kernel.words,
        group: kernel.group,
        arguments: kernel.arguments,
        size: kernel.size,
        tables: kernel.tables,
        checks,
    })
}
