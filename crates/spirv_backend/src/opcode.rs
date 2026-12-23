//! The numbers SPIR-V gives the instructions, and the enumerants, this backend writes. They come
//! from the SPIR-V specification, version 1.5, sections 3 and 3.42, and the GLSL.std.450 extended
//! instruction set, version 1.00.

/// An instruction's opcode: the low half of its first word.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(u16)]
pub(crate) enum Opcode {
    /// Imports a set of extended instructions, here GLSL.std.450.
    ExtInstImport = 11,
    /// Calls an extended instruction.
    ExtInst = 12,
    /// Says how the module addresses memory.
    MemoryModel = 14,
    /// Names a function a pipeline can start.
    EntryPoint = 15,
    /// Sets a property of an entry point, such as its workgroup size.
    ExecutionMode = 16,
    /// Declares a feature the module uses.
    Capability = 17,
    /// The type of no value.
    TypeVoid = 19,
    /// The type of a condition.
    TypeBool = 20,
    /// An integer type of a width.
    TypeInt = 21,
    /// A float type of a width.
    TypeFloat = 22,
    /// A vector of numbers.
    TypeVector = 23,
    /// An array of constant length.
    TypeArray = 28,
    /// A record of members.
    TypeStruct = 30,
    /// A pointer into one storage class.
    TypePointer = 32,
    /// A function's type.
    TypeFunction = 33,
    /// The condition true.
    ConstantTrue = 41,
    /// The condition false.
    ConstantFalse = 42,
    /// A number known at compile time.
    Constant = 43,
    /// A value whose bits are all zero.
    ConstantNull = 46,
    /// Starts a function.
    Function = 54,
    /// One parameter of the function being started.
    FunctionParameter = 55,
    /// Ends a function.
    FunctionEnd = 56,
    /// Calls a function.
    FunctionCall = 57,
    /// Declares memory for a value.
    Variable = 59,
    /// Reads through a pointer.
    Load = 61,
    /// Writes through a pointer.
    Store = 62,
    /// A pointer to a part of what a pointer points to.
    AccessChain = 65,
    /// Marks an id with a property.
    Decorate = 71,
    /// Marks a member of a struct type with a property.
    MemberDecorate = 72,
    /// Builds a record or array from its parts.
    CompositeConstruct = 80,
    /// Takes a part out of a record or array.
    CompositeExtract = 81,
    /// A float converted to a signed integer.
    ConvertFToS = 110,
    /// A float converted to an unsigned integer.
    ConvertFToU = 109,
    /// A signed integer converted to a float.
    ConvertSToF = 111,
    /// An unsigned integer converted to a float.
    ConvertUToF = 112,
    /// An integer converted to another width, filling with zeros.
    UConvert = 113,
    /// An integer converted to another width, repeating its sign.
    SConvert = 114,
    /// A float converted to another width.
    FConvert = 115,
    /// An address turned into a pointer.
    ConvertUToPtr = 120,
    /// The same bits read as another type.
    Bitcast = 124,
    /// `-a` on integers.
    SNegate = 126,
    /// `-a` on floats.
    FNegate = 127,
    /// `a + b` on integers.
    IAdd = 128,
    /// `a + b` on floats.
    FAdd = 129,
    /// `a - b` on integers.
    ISub = 130,
    /// `a - b` on floats.
    FSub = 131,
    /// `a * b` on integers.
    IMul = 132,
    /// `a * b` on floats.
    FMul = 133,
    /// Unsigned division.
    UDiv = 134,
    /// Signed division, rounded toward zero.
    SDiv = 135,
    /// `a / b` on floats.
    FDiv = 136,
    /// The remainder of an unsigned division.
    UMod = 137,
    /// An unsigned product twice as wide, as its low and high halves.
    UMulExtended = 151,
    /// A signed product twice as wide, as its low and high halves.
    SMulExtended = 152,
    /// `a == b` on conditions.
    LogicalEqual = 164,
    /// `a != b` on conditions.
    LogicalNotEqual = 165,
    /// `a or b` on conditions.
    LogicalOr = 166,
    /// `a and b` on conditions.
    LogicalAnd = 167,
    /// `not a`.
    LogicalNot = 168,
    /// `a if c else b`.
    Select = 169,
    /// `a == b` on integers.
    IEqual = 170,
    /// `a != b` on integers.
    INotEqual = 171,
    /// `a > b` on unsigned integers.
    UGreaterThan = 172,
    /// `a > b` on signed integers.
    SGreaterThan = 173,
    /// `a >= b` on unsigned integers.
    UGreaterThanEqual = 174,
    /// `a >= b` on signed integers.
    SGreaterThanEqual = 175,
    /// `a < b` on unsigned integers.
    ULessThan = 176,
    /// `a < b` on signed integers.
    SLessThan = 177,
    /// `a <= b` on unsigned integers.
    ULessThanEqual = 178,
    /// `a <= b` on signed integers.
    SLessThanEqual = 179,
    /// `a == b` on floats, false for NaN.
    FOrdEqual = 180,
    /// `a != b` on floats, true for NaN.
    FUnordNotEqual = 183,
    /// `a < b` on floats, false for NaN.
    FOrdLessThan = 184,
    /// `a > b` on floats, false for NaN.
    FOrdGreaterThan = 186,
    /// `a <= b` on floats, false for NaN.
    FOrdLessThanEqual = 188,
    /// `a >= b` on floats, false for NaN.
    FOrdGreaterThanEqual = 190,
    /// `a >> b`, filling with zeros.
    ShiftRightLogical = 194,
    /// `a >> b`, repeating the sign.
    ShiftRightArithmetic = 195,
    /// `a << b`.
    ShiftLeftLogical = 196,
    /// `a | b`.
    BitwiseOr = 197,
    /// `a ^ b`.
    BitwiseXor = 198,
    /// `a & b`.
    BitwiseAnd = 199,
    /// `~a`.
    Not = 200,
    /// Waits for every thread of the workgroup.
    ControlBarrier = 224,
    /// Swaps in a value if the memory holds an expected one, in one step.
    AtomicCompareExchange = 230,
    /// Marks a block as a loop's header, naming where the loop ends and continues.
    LoopMerge = 246,
    /// Marks a block as a branch's header, naming where its arms meet.
    SelectionMerge = 247,
    /// Starts a block.
    Label = 248,
    /// Jumps to a block.
    Branch = 249,
    /// Jumps to one of two blocks.
    BranchConditional = 250,
    /// Returns no value.
    Return = 253,
    /// Returns a value.
    ReturnValue = 254,
    /// Says that control never gets here.
    Unreachable = 255,
}

/// A feature a module declares with [`Opcode::Capability`]. The runtime reads the ones a kernel
/// declares to know what the device must support.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(u32)]
pub(crate) enum Capability {
    /// Compute shaders, which every Vulkan device has.
    Shader = 1,
    /// `f64`.
    Float64 = 10,
    /// `i64` and `u64`, which every kernel counts with.
    Int64 = 11,
    /// `i16` and `u16`.
    Int16 = 22,
    /// `i8` and `u8`, and the bytes a `bool` is stored in.
    Int8 = 39,
    /// 16-bit numbers in device memory.
    StorageBuffer16BitAccess = 4433,
    /// 8-bit numbers in device memory.
    StorageBuffer8BitAccess = 4448,
    /// Comparisons and arithmetic that treat NaN, the infinities and `-0.0` as IEEE 754 does.
    SignedZeroInfNanPreserve = 4466,
    /// Arithmetic rounded to the nearest value, ties to even, as on the CPU.
    RoundingModeRte = 4467,
    /// Pointers made from 64-bit addresses.
    PhysicalStorageBufferAddresses = 5347,
}

/// Where a pointer points, SPIR-V's storage class.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(u32)]
pub(crate) enum Storage {
    /// Values the device gives each thread, such as its number.
    Input = 1,
    /// Memory the threads of one workgroup share.
    Workgroup = 4,
    /// A variable of one thread, visible to every function.
    Private = 6,
    /// A variable of one function call.
    Function = 7,
    /// The few bytes the host sends with a dispatch.
    PushConstant = 9,
    /// Device memory reached by its 64-bit address.
    PhysicalStorageBuffer = 5349,
}

/// A function of the GLSL.std.450 set. Each one here is exact, so every device gives its one
/// right answer; the ones whose accuracy a driver may choose are not used.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(u32)]
pub(crate) enum Extended {
    /// The nearest whole number, ties to even.
    RoundEven = 2,
    /// The whole number toward zero.
    Trunc = 3,
    /// The absolute value.
    FAbs = 4,
    /// The largest whole number not above.
    Floor = 8,
    /// The smallest whole number not below.
    Ceil = 9,
    /// The square root, off by a few units in the last place.
    Sqrt = 31,
    /// One over the square root, off by at most two units in the last place.
    InverseSqrt = 32,
}

/// Values of the enumerations an instruction takes as operands.
pub(crate) mod operand {
    /// The addressing model whose storage buffer pointers are 64-bit addresses.
    pub(crate) const PHYSICAL_STORAGE_BUFFER_64: u32 = 5348;
    /// The memory model of GLSL, which Vulkan always supports.
    pub(crate) const GLSL_450: u32 = 1;
    /// The execution model of a compute kernel.
    pub(crate) const GL_COMPUTE: u32 = 5;
    /// The execution mode that sets the workgroup size.
    pub(crate) const LOCAL_SIZE: u32 = 17;
    /// The execution mode that keeps NaN, the infinities and `-0.0` for floats of one width.
    pub(crate) const SIGNED_ZERO_INF_NAN_PRESERVE: u32 = 4461;
    /// The execution mode that rounds floats of one width to nearest, ties to even.
    pub(crate) const ROUNDING_MODE_RTE: u32 = 4462;
    /// Marks a struct type as the layout of memory shared with the host.
    pub(crate) const BLOCK: u32 = 2;
    /// Marks a variable as one of the values the device provides.
    pub(crate) const BUILT_IN: u32 = 11;
    /// The byte offset of a member.
    pub(crate) const OFFSET: u32 = 35;
    /// Forbids fusing a float operation with another, which would change its bits.
    pub(crate) const NO_CONTRACTION: u32 = 42;
    /// The built-in number of the thread's workgroup.
    pub(crate) const WORKGROUP_ID: u32 = 26;
    /// The built-in number of the thread within its workgroup.
    pub(crate) const LOCAL_INVOCATION_ID: u32 = 27;
    /// Says that a load or store's address is a multiple of the number that follows.
    pub(crate) const ALIGNED: u32 = 2;
    /// The scope of the whole device, for atomic operations.
    pub(crate) const DEVICE_SCOPE: u64 = 1;
    /// The scope of one workgroup, for barriers.
    pub(crate) const WORKGROUP_SCOPE: u64 = 2;
    /// Orders workgroup memory: `AcquireRelease | WorkgroupMemory`.
    pub(crate) const WORKGROUP_ACQUIRE_RELEASE: u64 = 0x8 | 0x100;
}
