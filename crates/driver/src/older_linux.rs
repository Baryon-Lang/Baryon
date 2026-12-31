//! Lets a program built on a new Linux start on an older one.
//!
//! glibc, the C library of most Linux systems, keeps several versions of a function that changed,
//! and a linker binds a program to the newest one the building computer has. Baryon itself needs
//! glibc 2.34, and a few functions that a program or the runtime calls have a younger version:
//! `hypot` since 2.35, `fmod`, the remainder of `%`, since 2.38, and `acoshf`, `atanhf` and
//! `tgammaf`, for `f32`, since 2.43. A program that took a remainder on Ubuntu 24.04 stopped on
//! Ubuntu 22.04 before its first line, with ``version `GLIBC_2.38' not found``.
//!
//! Every glibc since 2.34 still has an older name with the same results, which [`YOUNGER`] lists.
//! So every module of a program carries [`older_functions`]: functions of the usual names, private
//! to the program, that jump to the older one. The runtime's calls reach them too, since the linker
//! takes a name from the program before it looks in a library. The jump takes the place of the one
//! the linker makes for a function of a shared library, so it costs nothing.
//!
//! Two more names, `pidfd_getpid` and `pidfd_spawnp`, came in glibc 2.39. Rust's standard library,
//! inside the runtime, uses them where the system has them, but naming them is enough to make a
//! program that starts another one ask for 2.39. The modules declare them hidden, so the linker
//! does not look for them in a library and leaves their addresses 0, which is how the standard
//! library learns that a system lacks them. It then starts programs as it does on such a system.
//!
//! macOS has no versions of functions, and gets nothing.

use std::fmt::Write as _;

/// The functions a program or the runtime may call whose newest version in glibc is younger than
/// 2.34, each with the older name that takes its place and, for x86-64, the glibc that brought
/// that name. The list is complete up to glibc 2.44; `objdump -T` of a program shows what it asks
/// for.
///
/// The first version of a function checks its arguments to set C's `errno`, which Baryon never
/// reads, before it calls the arithmetic. `fmod` is the operator `%`, so it takes the arithmetic
/// alone, which glibc names `__fmod_finite`: the same code as the newest `fmod`, where the first
/// version took 0.7 ns longer. In spite of the name it takes infinities and NaN too. Both were
/// compared bit for bit with the newest one, for 40 million pairs and for every `f32`: only
/// `tgammaf` differs, in the sign of a NaN, where the first version gives what every glibc before
/// 2.43 does.
const YOUNGER: [(&str, &str, &str); 7] = [
    ("acoshf", "acoshf", "2.2.5"),
    ("atanhf", "atanhf", "2.2.5"),
    ("fmod", "__fmod_finite", "2.15"),
    ("fmodf", "__fmodf_finite", "2.15"),
    ("hypot", "hypot", "2.2.5"),
    ("hypotf", "hypotf", "2.2.5"),
    ("tgammaf", "tgammaf", "2.2.5"),
];

/// The functions that no glibc before 2.35 has and that the runtime can do without.
const ABSENT: [&str; 2] = ["pidfd_getpid", "pidfd_spawnp"];

/// What to add to the text of a module of LLVM IR built on this computer: a function for each
/// name of [`YOUNGER`] and the absence of those of [`ABSENT`], or nothing where a function of the
/// C library has one version.
pub(crate) fn older_functions() -> String {
    if cfg!(all(target_os = "linux", target_env = "gnu")) {
        jumps(std::env::consts::ARCH)
    } else {
        String::new()
    }
}

/// The functions for a processor, as Rust names it, in the assembly that LLVM IR can hold.
/// Nothing for a processor without a Baryon that builds programs.
///
/// Each function is weak, so that every module of a program can have one and the linker keeps a
/// single copy; hidden, so that no shared library sees it; and in a section of its own, so that
/// a program that does not call it is linked without it.
fn jumps(processor: &str) -> String {
    let mut module = String::new();
    for (name, older, version) in YOUNGER {
        // On Arm every name came with its first glibc, 2.17. `x16` is the register
        // that the calling convention of Arm leaves to such jumps.
        let (version, jump): (_, &[String]) = match processor {
            "x86_64" => (version, &[format!("jmp *baryon_{name}@GOTPCREL(%rip)")]),
            "aarch64" => (
                "2.17",
                &[
                    format!("adrp x16, :got:baryon_{name}"),
                    format!("ldr x16, [x16, :got_lo12:baryon_{name}]"),
                    "br x16".to_owned(),
                ],
            ),
            _ => return module,
        };
        let directives = [
            format!(".symver baryon_{name},{older}@GLIBC_{version}"),
            format!(".section .text.{name},\\22ax\\22,@progbits"),
            ".p2align 4".to_owned(),
            format!(".weak {name}"),
            format!(".hidden {name}"),
            format!(".type {name},@function"),
            format!("{name}:"),
        ];
        let size = format!(".size {name},.-{name}");
        for line in directives.iter().chain(jump).chain([&size]) {
            // Writing to a `String` cannot fail.
            let _ = writeln!(module, "module asm \"{line}\"");
        }
    }
    for name in ABSENT {
        let _ = writeln!(
            module,
            "module asm \".weak {name}\"\nmodule asm \".hidden {name}\""
        );
    }
    module
}

#[cfg(test)]
mod tests {
    use super::{YOUNGER, jumps};

    /// Each processor asks for the older names at the versions it has, and an unknown one for none.
    #[test]
    fn each_processor_asks_for_the_older_names() {
        for processor in ["x86_64", "aarch64"] {
            let module = jumps(processor);
            for (name, older, version) in YOUNGER {
                let version = if processor == "aarch64" {
                    "2.17"
                } else {
                    version
                };
                let line =
                    format!("module asm \".symver baryon_{name},{older}@GLIBC_{version}\"\n");
                assert!(module.contains(&line), "{module}");
            }
        }
        assert_eq!(jumps("riscv64"), "");
    }
}
