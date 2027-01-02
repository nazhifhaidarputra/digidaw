//! Turns checked Digidaw IR into a WebAssembly module.
//!
//! The module imports only the `daw.*` functions it declares. It exports its `export`
//! functions and globals, and its memory under the name [`MEMORY_EXPORT`].

mod function;
mod scalar;
mod vector;

use karbeat_plugin_ir::{Constant, Global, Module, Signature, ValueType};
use thiserror::Error;
use wasm_encoder::{
    CodeSection, ConstExpr, EntityType, ExportKind, ExportSection, FunctionSection, GlobalSection,
    GlobalType, ImportSection, MemorySection, MemoryType, Module as WasmModule, TypeSection,
    ValType,
};

use crate::function::compile_function;

pub const MEMORY_EXPORT: &str = "memory";
pub const HOST_MODULE: &str = "daw";

/// Bytes in one page of WebAssembly memory.
pub const PAGE_BYTES: u32 = 65_536;

/// The most pages that 32-bit addresses can reach.
const MAX_PAGES: u32 = 65_536;

#[derive(Clone, Debug, Error, PartialEq, Eq)]
pub enum CodegenError {
    #[error("the memory limits are invalid: {minimum} to {maximum} pages")]
    InvalidMemory { minimum: u32, maximum: u32 },
    #[error("`{MEMORY_EXPORT}` is the name of the exported memory and cannot be used again")]
    ReservedExport,
    #[error("the module has too many functions or variables")]
    TooLarge,
}

/// How much memory a module starts with, and how far the host may grow it, in pages.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MemoryLimits {
    minimum: u32,
    maximum: u32,
}

impl MemoryLimits {
    pub fn new(minimum: u32, maximum: u32) -> Result<Self, CodegenError> {
        if minimum > maximum || maximum > MAX_PAGES {
            return Err(CodegenError::InvalidMemory { minimum, maximum });
        }
        Ok(Self { minimum, maximum })
    }

    /// A fixed size that holds at least `bytes`.
    pub fn fixed(bytes: u32) -> Self {
        let pages = bytes.div_ceil(PAGE_BYTES);
        Self {
            minimum: pages,
            maximum: pages,
        }
    }
}

/// Compiles a checked module to WebAssembly bytes.
pub fn generate(module: &Module, memory: MemoryLimits) -> Result<Vec<u8>, CodegenError> {
    let mut types = TypeSection::new();
    let mut imports = ImportSection::new();
    for import in &module.imports {
        let ty = add_type(&mut types, &import.signature);
        imports.import(HOST_MODULE, &import.name, EntityType::Function(ty));
    }

    let mut functions = FunctionSection::new();
    let mut code = CodeSection::new();
    for function in &module.functions {
        functions.function(add_type(&mut types, &function.signature));
        code.function(&compile_function(function)?);
    }

    let mut memories = MemorySection::new();
    memories.memory(MemoryType {
        minimum: memory.minimum.into(),
        maximum: Some(memory.maximum.into()),
        memory64: false,
        shared: false,
        page_size_log2: None,
    });

    let mut globals = GlobalSection::new();
    for global in &module.globals {
        add_global(&mut globals, global);
    }

    let mut wasm = WasmModule::new();
    wasm.section(&types);
    if !imports.is_empty() {
        wasm.section(&imports);
    }
    wasm.section(&functions)
        .section(&memories)
        .section(&globals)
        .section(&exports(module)?)
        .section(&code);
    Ok(wasm.finish())
}

fn add_type(types: &mut TypeSection, signature: &Signature) -> u32 {
    let index = types.len();
    types.ty().function(
        signature.parameters.iter().copied().map(wasm_type),
        signature.result.map(wasm_type),
    );
    index
}

fn add_global(globals: &mut GlobalSection, global: &Global) {
    let initial = match global.initial {
        Constant::I32(value) => ConstExpr::i32_const(value),
        Constant::I64(value) => ConstExpr::i64_const(value),
        Constant::F32(value) => ConstExpr::f32_const(value.into()),
        Constant::F64(value) => ConstExpr::f64_const(value.into()),
    };
    let ty = GlobalType {
        val_type: wasm_type(global.ty),
        mutable: true,
        shared: false,
    };
    globals.global(ty, &initial);
}

fn exports(module: &Module) -> Result<ExportSection, CodegenError> {
    let mut exports = ExportSection::new();
    exports.export(MEMORY_EXPORT, ExportKind::Memory, 0);

    // Functions are numbered after the imports.
    let functions = (module.imports.len()..).zip(&module.functions);
    for (index, function) in functions.filter(|(_, function)| function.exported) {
        add_export(&mut exports, &function.name, ExportKind::Func, index)?;
    }

    let globals = module.globals.iter().enumerate();
    for (index, global) in globals.filter(|(_, global)| global.exported) {
        add_export(&mut exports, &global.name, ExportKind::Global, index)?;
    }
    Ok(exports)
}

fn add_export(
    exports: &mut ExportSection,
    name: &str,
    kind: ExportKind,
    index: usize,
) -> Result<(), CodegenError> {
    if name == MEMORY_EXPORT {
        return Err(CodegenError::ReservedExport);
    }
    let index = u32::try_from(index).map_err(|_| CodegenError::TooLarge)?;
    exports.export(name, kind, index);
    Ok(())
}

fn wasm_type(ty: ValueType) -> ValType {
    match ty {
        ValueType::I32 | ValueType::U32 | ValueType::Bool | ValueType::Ptr => ValType::I32,
        ValueType::I64 | ValueType::U64 => ValType::I64,
        ValueType::F32 => ValType::F32,
        ValueType::F64 => ValType::F64,
        ValueType::V4F32 | ValueType::V2F64 | ValueType::V4Mask | ValueType::V2Mask => {
            ValType::V128
        }
    }
}
