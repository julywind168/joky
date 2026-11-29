//! Embedded source modules are parsed once and resolved in their own namespaces.
use super::*;
use std::{cell::RefCell, collections::HashMap, rc::Rc};

mod intrinsics;
#[cfg(test)]
mod qualification_tests;
#[cfg(test)]
mod tests;
#[cfg(test)]
mod visibility_tests;

#[derive(joky_image_derive::Image, Clone, Debug)]
pub(crate) struct DefinitionScope {
    pub module_name: String,
    pub lazy_functions: bool,
    pub imports: Arc<ImportScope>,
    pub nominals: Arc<HashMap<String, Type>>,
    pub members: BTreeSet<String>,
    pub records: BTreeSet<u64>,
}

#[derive(joky_image_derive::Image, Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum ImplicitImports {
    None,
    Types,
    All,
}

/// Privileges belong to these compiler-owned source definitions, never paths.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum SourceKind {
    Decimal,
    User,
    /// Source library without private-module imports or intrinsic privileges.
    Embedded,
    /// Supplies the compiler-only bindings used to lower SQL templates.
    Postgres,
    /// Source library allowed to import compiler-owned implementation modules.
    Library,
    /// Shared implementation modules cannot be imported by user code.
    InternalLibrary,
    FixedArrayStorage,
    FixedArrayLibrary,
    BufferStorage,
    BufferLibrary,
    Operators,
    Equality,
    Check,
    TypeCheck,
    Integer,
    Float,
    Text,
    InternalText,
    Json,
    Mem,
    Arena,
    Domain,
    Vm,
}

pub(super) struct SourceDefinition {
    pub kind: SourceKind,
    pub path: &'static str,
    pub source: &'static str,
    pub reexport_imports: bool,
    pub implicit: ImplicitImports,
}

pub(super) const SOURCES: &[SourceDefinition] = &[
    SourceDefinition {
        kind: SourceKind::Postgres,
        path: "joky/postgres",
        source: include_str!("../../stdlib/postgres.jk"),
        reexport_imports: false,
        implicit: ImplicitImports::None,
    },
    SourceDefinition {
        kind: SourceKind::Embedded,
        path: "joky/tls",
        source: include_str!("../../stdlib/tls.jk"),
        reexport_imports: false,
        implicit: ImplicitImports::None,
    },
    SourceDefinition {
        kind: SourceKind::Embedded,
        path: "joky/shutdown",
        source: include_str!("../../stdlib/shutdown.jk"),
        reexport_imports: false,
        implicit: ImplicitImports::None,
    },
    SourceDefinition {
        kind: SourceKind::BufferLibrary,
        path: "joky/password",
        source: include_str!("../../stdlib/password.jk"),
        reexport_imports: false,
        implicit: ImplicitImports::None,
    },
    SourceDefinition {
        kind: SourceKind::BufferLibrary,
        path: "joky/crypto",
        source: include_str!("../../stdlib/crypto.jk"),
        reexport_imports: false,
        implicit: ImplicitImports::None,
    },
    SourceDefinition {
        kind: SourceKind::BufferLibrary,
        path: "joky/uuid",
        source: include_str!("../../stdlib/uuid.jk"),
        reexport_imports: false,
        implicit: ImplicitImports::None,
    },
    SourceDefinition {
        kind: SourceKind::BufferLibrary,
        path: "joky/base64",
        source: include_str!("../../stdlib/base64.jk"),
        reexport_imports: false,
        implicit: ImplicitImports::None,
    },
    SourceDefinition {
        kind: SourceKind::BufferLibrary,
        path: "joky/url",
        source: include_str!("../../stdlib/url.jk"),
        reexport_imports: false,
        implicit: ImplicitImports::None,
    },
    SourceDefinition {
        kind: SourceKind::BufferLibrary,
        path: "joky/hex",
        source: include_str!("../../stdlib/hex.jk"),
        reexport_imports: false,
        implicit: ImplicitImports::None,
    },
    SourceDefinition {
        kind: SourceKind::BufferLibrary,
        path: "joky/protobuf",
        source: include_str!("../../stdlib/protobuf.jk"),
        reexport_imports: false,
        implicit: ImplicitImports::None,
    },
    SourceDefinition {
        kind: SourceKind::BufferLibrary,
        path: "joky/random",
        source: include_str!("../../stdlib/random.jk"),
        reexport_imports: false,
        implicit: ImplicitImports::None,
    },
    SourceDefinition {
        kind: SourceKind::Operators,
        path: "joky/ops",
        source: include_str!("../../stdlib/ops.jk"),
        reexport_imports: false,
        implicit: ImplicitImports::None,
    },
    SourceDefinition {
        kind: SourceKind::Library,
        path: "joky/time",
        source: include_str!("../../stdlib/time.jk"),
        reexport_imports: true,
        implicit: ImplicitImports::None,
    },
    SourceDefinition {
        kind: SourceKind::InternalLibrary,
        path: "joky/internal/time",
        source: include_str!("../../stdlib/internal/time.jk"),
        reexport_imports: false,
        implicit: ImplicitImports::None,
    },
    SourceDefinition {
        kind: SourceKind::Embedded,
        path: "joky/assertions",
        source: include_str!("../../stdlib/assertions.jk"),
        reexport_imports: false,
        implicit: ImplicitImports::None,
    },
    SourceDefinition {
        kind: SourceKind::BufferLibrary,
        path: "joky/testing",
        source: include_str!("../../stdlib/testing.jk"),
        reexport_imports: false,
        implicit: ImplicitImports::None,
    },
    SourceDefinition {
        kind: SourceKind::Library,
        path: "joky/task",
        source: include_str!("../../stdlib/task.jk"),
        reexport_imports: false,
        implicit: ImplicitImports::None,
    },
    SourceDefinition {
        kind: SourceKind::InternalText,
        path: "joky/internal/text",
        source: include_str!("../../stdlib/internal/text.jk"),
        reexport_imports: false,
        implicit: ImplicitImports::None,
    },
    SourceDefinition {
        kind: SourceKind::Library,
        path: "joky/clone",
        source: include_str!("../../stdlib/clone.jk"),
        reexport_imports: false,
        implicit: ImplicitImports::None,
    },
    SourceDefinition {
        kind: SourceKind::BufferLibrary,
        path: "joky/iter",
        source: include_str!("../../stdlib/iter.jk"),
        reexport_imports: true,
        implicit: ImplicitImports::None,
    },
    SourceDefinition {
        kind: SourceKind::InternalLibrary,
        path: "joky/internal/iteration",
        source: include_str!("../../stdlib/internal/iteration.jk"),
        reexport_imports: false,
        implicit: ImplicitImports::None,
    },
    SourceDefinition {
        kind: SourceKind::FixedArrayStorage,
        path: "joky/internal/fixed_array",
        source: include_str!("../../stdlib/internal/fixed_array.jk"),
        reexport_imports: false,
        implicit: ImplicitImports::None,
    },
    SourceDefinition {
        kind: SourceKind::FixedArrayLibrary,
        path: "joky/fixed_array",
        source: include_str!("../../stdlib/fixed_array.jk"),
        reexport_imports: false,
        implicit: ImplicitImports::None,
    },
    SourceDefinition {
        kind: SourceKind::Arena,
        path: "joky/arena",
        source: include_str!("../../stdlib/arena.jk"),
        reexport_imports: false,
        implicit: ImplicitImports::None,
    },
    SourceDefinition {
        kind: SourceKind::Embedded,
        path: "joky/fs",
        source: include_str!("../../stdlib/fs.jk"),
        reexport_imports: false,
        implicit: ImplicitImports::None,
    },
    SourceDefinition {
        kind: SourceKind::BufferLibrary,
        path: "joky/path",
        source: include_str!("../../stdlib/path.jk"),
        reexport_imports: false,
        implicit: ImplicitImports::None,
    },
    SourceDefinition {
        kind: SourceKind::Embedded,
        path: "joky/log",
        source: include_str!("../../stdlib/log.jk"),
        reexport_imports: false,
        implicit: ImplicitImports::None,
    },
    SourceDefinition {
        kind: SourceKind::Embedded,
        path: "joky/http",
        source: include_str!("../../stdlib/http.jk"),
        reexport_imports: false,
        implicit: ImplicitImports::None,
    },
    SourceDefinition {
        kind: SourceKind::BufferLibrary,
        path: "joky/session",
        source: include_str!("../../stdlib/session.jk"),
        reexport_imports: false,
        implicit: ImplicitImports::None,
    },
    SourceDefinition {
        kind: SourceKind::Vm,
        path: "joky/vm",
        source: include_str!("../../stdlib/vm.jk"),
        reexport_imports: false,
        implicit: ImplicitImports::None,
    },
    SourceDefinition {
        kind: SourceKind::BufferLibrary,
        path: "joky/outbox",
        source: include_str!("../../stdlib/outbox.jk"),
        reexport_imports: false,
        implicit: ImplicitImports::None,
    },
    SourceDefinition {
        kind: SourceKind::BufferLibrary,
        path: "joky/admission",
        source: include_str!("../../stdlib/admission.jk"),
        reexport_imports: false,
        implicit: ImplicitImports::None,
    },
    SourceDefinition {
        kind: SourceKind::Domain,
        path: "joky/domain",
        source: include_str!("../../stdlib/domain.jk"),
        reexport_imports: false,
        implicit: ImplicitImports::None,
    },
    SourceDefinition {
        kind: SourceKind::BufferLibrary,
        path: "joky/json/typed",
        source: include_str!("../../stdlib/json_typed.jk"),
        reexport_imports: false,
        implicit: ImplicitImports::None,
    },
    SourceDefinition {
        kind: SourceKind::Json,
        path: "joky/json",
        source: include_str!("../../stdlib/json.jk"),
        reexport_imports: false,
        implicit: ImplicitImports::None,
    },
    SourceDefinition {
        kind: SourceKind::InternalLibrary,
        path: "joky/internal/resolve",
        source: include_str!("../../stdlib/internal/resolve.jk"),
        reexport_imports: false,
        implicit: ImplicitImports::None,
    },
    SourceDefinition {
        kind: SourceKind::BufferLibrary,
        path: "joky/dns",
        source: include_str!("../../stdlib/dns.jk"),
        reexport_imports: true,
        implicit: ImplicitImports::None,
    },
    SourceDefinition {
        kind: SourceKind::BufferLibrary,
        path: "joky/tcp",
        source: include_str!("../../stdlib/tcp.jk"),
        reexport_imports: false,
        implicit: ImplicitImports::None,
    },
    SourceDefinition {
        kind: SourceKind::Mem,
        path: "joky/mem",
        source: include_str!("../../stdlib/mem.jk"),
        reexport_imports: false,
        implicit: ImplicitImports::None,
    },
    SourceDefinition {
        kind: SourceKind::BufferLibrary,
        path: "joky/process",
        source: include_str!("../../stdlib/process.jk"),
        reexport_imports: false,
        implicit: ImplicitImports::None,
    },
    SourceDefinition {
        kind: SourceKind::BufferLibrary,
        path: "joky/io",
        source: include_str!("../../stdlib/io.jk"),
        reexport_imports: false,
        implicit: ImplicitImports::None,
    },
    SourceDefinition {
        kind: SourceKind::Embedded,
        path: "joky/show",
        source: include_str!("../../stdlib/show.jk"),
        reexport_imports: false,
        implicit: ImplicitImports::None,
    },
    SourceDefinition {
        kind: SourceKind::Text,
        path: "joky/string",
        source: include_str!("../../stdlib/string.jk"),
        reexport_imports: false,
        implicit: ImplicitImports::None,
    },
    SourceDefinition {
        kind: SourceKind::TypeCheck,
        path: "joky/internal/types",
        source: include_str!("../../stdlib/internal/types.jk"),
        reexport_imports: false,
        implicit: ImplicitImports::None,
    },
    SourceDefinition {
        kind: SourceKind::Check,
        path: "joky/check",
        source: include_str!("../../stdlib/check.jk"),
        reexport_imports: false,
        implicit: ImplicitImports::None,
    },
    SourceDefinition {
        kind: SourceKind::BufferStorage,
        path: "joky/internal/buffer",
        source: include_str!("../../stdlib/internal/buffer.jk"),
        reexport_imports: false,
        implicit: ImplicitImports::None,
    },
    SourceDefinition {
        kind: SourceKind::BufferLibrary,
        path: "joky/shared",
        source: include_str!("../../stdlib/shared.jk"),
        reexport_imports: false,
        implicit: ImplicitImports::None,
    },
    SourceDefinition {
        kind: SourceKind::BufferLibrary,
        path: "joky/array",
        source: include_str!("../../stdlib/array.jk"),
        reexport_imports: false,
        implicit: ImplicitImports::None,
    },
    SourceDefinition {
        kind: SourceKind::BufferLibrary,
        path: "joky/element",
        source: include_str!("../../stdlib/element.jk"),
        reexport_imports: false,
        implicit: ImplicitImports::None,
    },
    SourceDefinition {
        kind: SourceKind::BufferLibrary,
        path: "joky/slice",
        source: include_str!("../../stdlib/slice.jk"),
        reexport_imports: false,
        implicit: ImplicitImports::None,
    },
    SourceDefinition {
        kind: SourceKind::Embedded,
        path: "joky/option",
        source: include_str!("../../stdlib/option.jk"),
        reexport_imports: false,
        implicit: ImplicitImports::None,
    },
    SourceDefinition {
        kind: SourceKind::Embedded,
        path: "joky/result",
        source: include_str!("../../stdlib/result.jk"),
        reexport_imports: false,
        implicit: ImplicitImports::None,
    },
    SourceDefinition {
        kind: SourceKind::Integer,
        path: "joky/integer",
        source: include_str!("../../stdlib/integer.jk"),
        reexport_imports: true,
        implicit: ImplicitImports::Types,
    },
    SourceDefinition {
        kind: SourceKind::Decimal,
        path: "joky/internal/decimal",
        source: include_str!("../../stdlib/internal/decimal.jk"),
        reexport_imports: false,
        implicit: ImplicitImports::None,
    },
    SourceDefinition {
        kind: SourceKind::Float,
        path: "joky/float",
        source: include_str!("../../stdlib/float.jk"),
        reexport_imports: true,
        implicit: ImplicitImports::Types,
    },
    SourceDefinition {
        kind: SourceKind::BufferLibrary,
        path: "joky/ord",
        source: include_str!("../../stdlib/ord.jk"),
        reexport_imports: false,
        implicit: ImplicitImports::None,
    },
    SourceDefinition {
        kind: SourceKind::Equality,
        path: "joky/eq",
        source: include_str!("../../stdlib/eq.jk"),
        reexport_imports: false,
        implicit: ImplicitImports::None,
    },
    SourceDefinition {
        kind: SourceKind::BufferLibrary,
        path: "joky/hash",
        source: include_str!("../../stdlib/hash.jk"),
        reexport_imports: false,
        implicit: ImplicitImports::None,
    },
    SourceDefinition {
        kind: SourceKind::BufferLibrary,
        path: "joky/map",
        source: include_str!("../../stdlib/map.jk"),
        reexport_imports: false,
        implicit: ImplicitImports::None,
    },
    SourceDefinition {
        kind: SourceKind::BufferLibrary,
        path: "joky/list",
        source: include_str!("../../stdlib/list.jk"),
        reexport_imports: false,
        implicit: ImplicitImports::None,
    },
    SourceDefinition {
        kind: SourceKind::BufferLibrary,
        path: "joky/set",
        source: include_str!("../../stdlib/set.jk"),
        reexport_imports: false,
        implicit: ImplicitImports::None,
    },
    SourceDefinition {
        kind: SourceKind::Embedded,
        path: PRELUDE,
        source: include_str!("../../stdlib/prelude.jk"),
        reexport_imports: true,
        implicit: ImplicitImports::All,
    },
];

#[derive(joky_image_derive::Image, Clone, Debug)]
pub(super) struct SourceModule {
    pub private: bool,
    pub lazy_hosts: BTreeSet<String>,
    module: Module,
    pub exports: ImportScope,
    /// Unspellable compiler aliases may access these checked implementation entries.
    pub compiler_exports: ImportScope,
    dependencies: Vec<String>,
    pub implicit: ImplicitImports,
}

#[derive(Clone, Debug, Default)]
pub(crate) struct StandardLibrary {
    pub(super) modules: BTreeMap<String, Rc<SourceModule>>,
}

/// Only embedded declarations survive between compilations. Per-compilation
/// graphs share prepared modules by identity, and add their own user modules.
#[derive(Debug, Default)]
pub(crate) struct StandardCache {
    prepared: RefCell<StandardLibrary>,
    #[cfg(test)]
    fixture: std::cell::OnceCell<StandardLibrary>,
}

impl StandardCache {
    #[cfg(test)]
    pub(crate) fn set(&self, library: StandardLibrary) -> Result<(), StandardLibrary> {
        self.fixture.set(library)
    }

    pub(super) fn for_module(
        &self,
        module: &Module,
        prelude: bool,
    ) -> Result<StandardLibrary, Error> {
        if let Some(import) = module.imports.iter().find(|i| i.path == "joky/drop") {
            return Err(error(import.span, ErrorCode::InvalidImport,
                "joky/drop has been removed; use explicit lifecycle methods for business actions; owned fields and host resources are released automatically"));
        }
        #[cfg(test)]
        if let Some(library) = self.fixture.get() {
            return Ok(library.clone());
        }
        let mut cache = self.prepared.borrow_mut();
        let mut roots = module
            .imports
            .iter()
            .map(|i| i.path.as_str())
            .chain(prelude.then_some(PRELUDE))
            .chain(uses_equality(module).then_some("joky/eq"));
        // Most calls reuse already prepared entries. The isolated registry is
        // needed only when binding a new embedded module's own declarations.
        let mut registry = None;
        for path in &mut roots {
            if !cache.modules.contains_key(path) && SOURCES.iter().any(|s| s.path == path) {
                cache.load(
                    path,
                    SOURCES,
                    load_prelude_module,
                    registry.get_or_insert_with(|| TypeRegistry::new().with_prelude(false)),
                    &mut Vec::new(),
                )?;
            }
        }
        Ok(cache.clone())
    }
}

impl StandardLibrary {
    #[cfg(test)]
    pub(super) fn new() -> Self {
        Self::from_sources(SOURCES).expect("valid embedded source modules")
    }

    #[cfg(test)]
    fn from_sources(sources: &[SourceDefinition]) -> Result<Self, Error> {
        let mut library = Self {
            modules: BTreeMap::new(),
        };
        let registry = TypeRegistry::new().with_prelude(false);
        for source in sources {
            library.load(source.path, sources, |_| None, &registry, &mut Vec::new())?;
        }
        Ok(library)
    }

    fn load(
        &mut self,
        path: &str,
        sources: &[SourceDefinition],
        image: fn(&str) -> Option<SourceModule>,
        registry: &TypeRegistry,
        stack: &mut Vec<String>,
    ) -> Result<(), Error> {
        if self.modules.contains_key(path) {
            return Ok(());
        }
        check_dependency_depth(Span::empty(0), path, stack)?;
        if let Some(module) = image(path) {
            stack.push(path.into());
            for dependency in &module.dependencies {
                self.load(dependency, sources, image, registry, stack)?;
            }
            stack.pop();
            self.modules.insert(path.into(), Rc::new(module));
            return Ok(());
        }
        let source = sources
            .iter()
            .find(|source| source.path == path)
            .ok_or_else(|| {
                error(
                    Span::empty(0),
                    ErrorCode::InvalidImport,
                    format!("Unknown embedded source module '{path}'"),
                )
            })?;
        stack.push(path.into());
        // Embedded modules parse against a real source snapshot so their
        // diagnostics point into the stdlib text instead of the import site.
        let file = crate::SourceFile::builtin(path, source.source);
        let mut module =
            crate::parser::parse_with_source(source.source, file.id()).map_err(|error| {
                let mut sources = crate::SourceMap::default();
                sources.insert(file.clone());
                Error::from(error).with_sources(&sources)
            })?;
        Arc::make_mut(&mut module.sources).insert(file);
        if source.kind == SourceKind::BufferStorage {
            bind_buffer_definitions(&mut module)?;
        }
        if source.kind == SourceKind::FixedArrayStorage {
            for alias in &mut module.type_aliases {
                let shape = Arc::new(crate::core::types::FixedArrayType {
                    element: Type::Parameter(alias.type_params[0].clone()),
                    length: crate::core::types::ConstArgument::Parameter(
                        alias.type_params[1].clone(),
                    ),
                });
                alias.target = if alias.name == "Init" {
                    Type::FixedArrayInit(shape)
                } else {
                    Type::FixedArray(shape)
                };
            }
        }
        intrinsics::bind_functions(&mut module, source.kind)?;
        crate::core::json_derive::expand(&mut module)?;
        // Source modules never inherit the consumer's implicit prelude or hosts.
        for import in &module.imports {
            self.load(&import.path, sources, image, registry, stack)?;
        }
        self.prepare(
            path,
            module,
            registry,
            source.reexport_imports,
            source.implicit,
            source.kind,
        )?;
        stack.pop();
        Ok(())
    }

    pub(super) fn prepare(
        &mut self,
        path: &str,
        mut module: Module,
        registry: &TypeRegistry,
        reexport_imports: bool,
        implicit: ImplicitImports,
        kind: SourceKind,
    ) -> Result<(), Error> {
        if matches!(kind, SourceKind::BufferLibrary) {
            for record in &mut module.records {
                record.array = path == "joky/array" && record.name == "Array";
                record.shared = path == "joky/shared" && record.name == "Shared";
                record.list = path == "joky/list" && record.name == "List";
                record.map = path == "joky/map" && record.name == "Map";
                record.set = path == "joky/set" && record.name == "Set";
            }
        }
        let (mut scope, required) = bind(
            &module,
            registry,
            &self.modules,
            matches!(
                kind,
                SourceKind::Library
                    | SourceKind::InternalLibrary
                    | SourceKind::FixedArrayLibrary
                    | SourceKind::BufferLibrary
                    | SourceKind::Integer
                    | SourceKind::Float
                    | SourceKind::Decimal
                    | SourceKind::Text
                    | SourceKind::InternalText
                    | SourceKind::Equality
                    | SourceKind::Json
                    | SourceKind::Domain
                    | SourceKind::Vm
            ),
            kind == SourceKind::User,
        )?;
        let mut exports = ImportScope::default();
        if reexport_imports {
            for member in module.imports.iter().flat_map(|import| &import.members) {
                let name = member.alias.as_ref().unwrap_or(&member.name);
                if let Some(binding) = scope
                    .types
                    .get(name)
                    .filter(|_| member.kind == ImportMemberKind::Type)
                {
                    exports.types.insert(name.clone(), binding.clone());
                } else if let Some(binding) = scope.traits.get(name) {
                    exports.traits.insert(name.clone(), binding.clone());
                } else if let Some(binding) = scope.constructors.get(name) {
                    exports.constructors.insert(name.clone(), binding.clone());
                } else if let Some(binding) = scope.functions.get(name) {
                    exports.functions.insert(name.clone(), binding.clone());
                } else if let Some(binding) = scope.constants.get(name) {
                    exports.constants.insert(name.clone(), binding.clone());
                }
            }
        }
        let mut constructors: BTreeMap<String, Vec<ConstructorBinding>> = BTreeMap::new();
        for declaration in &mut module.enums {
            let name = declaration.name.clone();
            declaration.name = format!("{path}.{name}");
            let binding = TypeBinding {
                name: declaration.name.clone(),
                declaration: Some(declaration.id),
                resolved: None,
            };
            scope.types.insert(name.clone(), binding.clone());
            scope.types.insert(binding.name.clone(), binding.clone());
            if declaration.public {
                exports.types.insert(name, binding.clone());
            }
            for variant in &declaration.variants {
                let constructor = ConstructorBinding {
                    enumeration: binding.clone(),
                    variant: variant.name.clone(),
                };
                if declaration.public {
                    exports
                        .constructors
                        .entry(variant.name.clone())
                        .or_default()
                        .push(constructor.clone());
                }
                constructors
                    .entry(variant.name.clone())
                    .or_default()
                    .push(constructor);
            }
        }
        scope.constructors.extend(constructors);
        for declaration in &mut module.records {
            let name = declaration.name.clone();
            declaration.name = format!("{path}.{name}");
            let binding = TypeBinding {
                name: declaration.name.clone(),
                declaration: Some(declaration.id),
                resolved: None,
            };
            scope.types.insert(name.clone(), binding.clone());
            scope.types.insert(binding.name.clone(), binding.clone());
            if declaration.public {
                exports.types.insert(name, binding);
            }
        }
        for declaration in &mut module.traits {
            declaration.is_add = kind == SourceKind::Operators && declaration.name == "Add";
            declaration.is_eq = kind == SourceKind::Equality && declaration.name == "Eq";
            let name = declaration.name.clone();
            declaration.name = format!("{path}.{name}");
            let binding = TraitBinding {
                name: declaration.name.clone(),
                id: declaration.self_parameter.id,
            };
            scope.traits.insert(name.clone(), binding.clone());
            if declaration.public {
                exports.traits.insert(name, binding);
            }
        }
        for item in &mut module.items {
            let Item::FnDef(function) = item else {
                if let Item::ExternFn(function) = item {
                    scope
                        .functions
                        .insert(function.name.clone(), function.name.clone());
                }
                continue;
            };
            let name = function.name.clone();
            function.name = format!("{path}.{name}");
            if scope.constructors.contains_key(&name)
                || scope
                    .functions
                    .get(&name)
                    .is_some_and(|value| value == &function.name)
            {
                return Err(error(
                    function.span,
                    ErrorCode::DuplicateDefinition,
                    format!("Duplicate exported value '{name}'"),
                ));
            }
            if function.public
                && !matches!(
                    function.compiler_intrinsic,
                    Some(crate::parser::ast::CompilerIntrinsic::RuneFromValidU32)
                )
            {
                exports
                    .functions
                    .insert(name.clone(), function.name.clone());
            }
            scope.functions.insert(name, function.name.clone());
            scope
                .functions
                .insert(function.name.clone(), function.name.clone());
        }
        for implementation in &mut module.implementations {
            implementation.origin = Some(path.into());
            if let Some(binding) = scope.types.get(&implementation.target_name) {
                implementation.target_name.clone_from(&binding.name);
            }
        }
        let own = (
            module.enums.len(),
            module.records.len(),
            module.items.len(),
            module.implementations.len(),
            module.traits.len(),
            module.constants.len(),
        );
        // Constants must be visible to the defining module's own bodies, so
        // they join the scope before it is frozen into `DefinitionScope`.
        for constant in &mut module.constants {
            constant.path = Some(path.into());
            let canonical = format!("{path}.{}", constant.name);
            scope
                .constants
                .insert(constant.name.clone(), canonical.clone());
            scope.constants.insert(canonical.clone(), canonical.clone());
            if constant.public {
                exports.constants.insert(constant.name.clone(), canonical);
            }
        }
        let mut compiler_exports = ImportScope::default();
        if kind == SourceKind::Postgres {
            // SQL syntax needs a private builder, not an additional public API.
            compiler_exports
                .types
                .insert("SqlBuilder".into(), scope.types["SqlBuilder"].clone());
            for name in ["__sql_text", "__sql_identifier", "__sql_parameter"] {
                compiler_exports
                    .functions
                    .insert(name.into(), scope.functions[name].clone());
            }
            for name in ["new", "finish"] {
                compiler_exports
                    .members
                    .insert(format!("{path}.SqlBuilder.{name}"));
            }
        }
        module.scope = Some(Arc::new(scope));
        module
            .imports
            .retain(|import| !self.modules.contains_key(&import.path));
        // Resolve hosts in the defining module, before dependencies are appended.
        let mut module = crate::core::resolver::resolve(&module, &registry.hosts)?;
        let own_items = module.items.len();
        self.append(&mut module, &required);
        let aliases = crate::core::types::type_definitions(registry, &module)?;
        for alias in &module.type_aliases {
            let binding = TypeBinding {
                name: format!("{path}.{}", alias.name),
                declaration: None,
                resolved: Some(aliases[&alias.name].clone()),
            };
            Arc::make_mut(module.scope.as_mut().unwrap())
                .types
                .insert(alias.name.clone(), binding.clone());
            if alias.public {
                exports.types.insert(alias.name.clone(), binding);
            }
        }
        // A bound scope suppresses expansion, including while this cache is built.
        let mut module = registry.resolve_aliases(&module)?;
        intrinsics::validate_signatures(&module.items[..own_items])?;
        let definition_scope = Arc::new(DefinitionScope {
            module_name: path.into(),
            lazy_functions: kind != SourceKind::User,
            records: module.records.iter().take(own.1).map(|r| r.id).collect(),
            imports: module.scope.clone().unwrap(),
            nominals: Arc::new(crate::core::types::nominal_types(registry, &module)?),
            members: module
                .implementations
                .iter()
                .take(own.3)
                .filter(|implementation| implementation.trait_name.is_none())
                .flat_map(|implementation| {
                    implementation
                        .methods
                        .iter()
                        .map(|method| &method.name)
                        .chain(
                            implementation
                                .constants
                                .iter()
                                .map(|constant| &constant.name),
                        )
                        .map(|name| format!("{}.{name}", implementation.target_name))
                })
                .chain(module.scope.as_ref().unwrap().members.iter().cloned())
                .collect(),
        });
        module.enums.truncate(own.0);
        module.records.truncate(own.1);
        for record in &mut module.records {
            record.imported = true;
        }
        module.items.truncate(own_items);
        module.implementations.truncate(own.3);
        module.traits.truncate(own.4);
        module.constants.truncate(own.5);
        for declaration in &mut module.traits {
            declaration.scope = Some(definition_scope.clone());
        }
        module.imports.clear();
        for implementation in &module.implementations {
            if implementation.trait_name.is_some() {
                continue;
            }
            for method in &implementation.methods {
                if method.public {
                    exports
                        .members
                        .insert(format!("{}.{}", implementation.target_name, method.name));
                }
            }
            for constant in &implementation.constants {
                if constant.public {
                    exports
                        .members
                        .insert(format!("{}.{}", implementation.target_name, constant.name));
                }
            }
        }
        for item in &mut module.items {
            if let Item::FnDef(function) = item {
                function.scope = Some(definition_scope.clone());
            }
        }
        for implementation in &mut module.implementations {
            let mut scope = definition_scope.clone();
            if let Some(generated) = &implementation.scope {
                let imports = Arc::make_mut(&mut Arc::make_mut(&mut scope).imports);
                imports.traits.extend(generated.imports.traits.clone());
            }
            implementation.scope = Some(scope.clone());
            for function in &mut implementation.methods {
                function.scope = Some(scope.clone());
            }
            for constant in &mut implementation.constants {
                constant.scope = Some(definition_scope.clone());
            }
        }
        for constant in &mut module.constants {
            constant.scope = Some(definition_scope.clone());
        }
        self.modules.insert(
            path.into(),
            Rc::new(SourceModule {
                lazy_hosts: if kind != SourceKind::User {
                    module
                        .items
                        .iter()
                        .filter_map(|item| match item {
                            Item::ExternFn(f) => Some(f.name.clone()),
                            _ => None,
                        })
                        .collect()
                } else {
                    BTreeSet::new()
                },
                private: matches!(
                    kind,
                    SourceKind::InternalLibrary
                        | SourceKind::InternalText
                        | SourceKind::FixedArrayStorage
                        | SourceKind::BufferStorage
                        | SourceKind::TypeCheck
                        | SourceKind::Decimal
                ),
                module,
                exports,
                compiler_exports,
                dependencies: required.into_iter().collect(),
                implicit,
            }),
        );
        Ok(())
    }

    pub(super) fn append(&self, module: &mut Module, required: &BTreeSet<String>) {
        let mut seen = BTreeSet::new();
        let mut pending: Vec<_> = required.iter().rev().map(String::as_str).collect();
        while let Some(path) = pending.pop() {
            if !seen.insert(path) {
                continue;
            }
            let source = &self.modules[path];
            let imported = source.module.clone();
            Arc::make_mut(&mut module.sources).extend(&imported.sources);
            if let Some(scope) = &mut module.scope {
                for name in &source.lazy_hosts {
                    if !module
                        .items
                        .iter()
                        .any(|item| matches!(item, Item::ExternFn(f) if &f.name == name))
                        || scope.lazy_hosts.contains(name)
                    {
                        Arc::make_mut(scope).lazy_hosts.insert(name.clone());
                    }
                }
                Arc::make_mut(scope)
                    .members
                    .extend(source.exports.members.iter().cloned());
            }
            module.enums.extend(imported.enums);
            module.records.extend(imported.records);
            module.constants.extend(imported.constants);
            for item in imported.items {
                if let Item::ExternFn(function) = &item {
                    if !source.lazy_hosts.contains(&function.name) {
                        Arc::make_mut(module.scope.as_mut().unwrap())
                            .lazy_hosts
                            .remove(&function.name);
                    }
                    Arc::make_mut(module.scope.as_mut().unwrap())
                        .imported_functions
                        .insert(function.name.clone());
                    if module.items.iter().any(|item| matches!(item, Item::ExternFn(existing) if existing.name == function.name && existing.c_abi == function.c_abi && existing.suspends == function.suspends && existing.ret_ty == function.ret_ty && existing.params.iter().map(|p| &p.ty).eq(function.params.iter().map(|p| &p.ty)))) {
                        continue;
                    }
                }
                module.items.push(item);
            }
            module.implementations.extend(imported.implementations);
            module.traits.extend(imported.traits);
            pending.extend(source.dependencies.iter().rev().map(String::as_str));
        }
    }
}

/// Canonical dependency names are implementation details, never implicit imports.
pub(super) fn record_imported_functions(module: &mut Module) {
    let scope = Arc::make_mut(module.scope.as_mut().unwrap());
    for item in &module.items {
        if let Item::FnDef(function) = item {
            if function.scope.is_some() {
                scope.imported_functions.insert(function.name.clone());
            }
        }
    }
}

/// Install internal buffer type identities only on the trusted storage AST.
fn bind_buffer_definitions(module: &mut Module) -> Result<(), Error> {
    for name in ["Buffer", "Element", "Slice", "Iter", "PairIter", "Entry"] {
        let alias = module
            .type_aliases
            .iter_mut()
            .find(|alias| alias.name == name && alias.type_params.len() == 1)
            .ok_or_else(|| {
                error(
                    Span::empty(0),
                    ErrorCode::InvalidState,
                    "Missing compiler buffer type definition",
                )
            })?;
        let element = Arc::new(Type::Parameter(alias.type_params[0].clone()));
        alias.target = match name {
            "Buffer" => Type::Buffer(element),
            "Element" => Type::BufferElement(element),
            "Slice" => Type::BufferSlice(element),
            "Iter" => Type::BufferIterator(element),
            "PairIter" => Type::BufferPairIterator(element),
            _ => Type::BufferEntry(element),
        };
    }
    Ok(())
}

// Test-only wrappers run against the one production algorithm and its fields.
#[cfg(test)]
pub(crate) fn map_test_library() -> StandardLibrary {
    use std::sync::OnceLock;
    static SOURCE: OnceLock<String> = OnceLock::new();
    thread_local! {
        static LIBRARY: StandardLibrary = {
            let source = SOURCE.get_or_init(|| format!("{}\n{}", include_str!("../../stdlib/map.jk"), include_str!("../../../tests/fixtures/map_invariants.jk")));
            let definitions: Vec<_> = SOURCES.iter().map(|s| SourceDefinition {
                kind: s.kind, path: s.path, source: if s.path == "joky/map" { source } else { s.source },
                reexport_imports: s.reexport_imports, implicit: s.implicit,
            }).collect();
            StandardLibrary::from_sources(&definitions).unwrap()
        };
    }
    LIBRARY.with(Clone::clone)
}

// Text boundary probes use the production private algorithm without exporting
// it in the ordinary standard library or synthesizing unsafe buffer metadata.
#[cfg(test)]
pub(crate) fn string_test_library() -> StandardLibrary {
    use std::sync::OnceLock;
    static SOURCE: OnceLock<String> = OnceLock::new();
    thread_local! {
        static LIBRARY: StandardLibrary = {
            let source = SOURCE.get_or_init(|| format!("{}\n{}", include_str!("../../stdlib/string.jk"), include_str!("../../../tests/fixtures/string_length_invariants.jk")));
            let definitions: Vec<_> = SOURCES.iter().map(|definition| SourceDefinition {
                kind: definition.kind, path: definition.path,
                source: if definition.path == "joky/string" { source } else { definition.source },
                reexport_imports: definition.reexport_imports, implicit: definition.implicit,
            }).collect();
            StandardLibrary::from_sources(&definitions).unwrap()
        };
    }
    LIBRARY.with(Clone::clone)
}

// List probes inspect the real private slots without adding a production API.
#[cfg(test)]
pub(crate) fn list_test_library() -> StandardLibrary {
    use std::sync::OnceLock;
    static SOURCE: OnceLock<String> = OnceLock::new();
    thread_local! {
        static LIBRARY: StandardLibrary = {
            let source = SOURCE.get_or_init(|| format!("{}\n{}", include_str!("../../stdlib/list.jk"), include_str!("../../../tests/fixtures/list_invariants.jk")));
            let definitions: Vec<_> = SOURCES.iter().map(|s| SourceDefinition {
                kind: s.kind, path: s.path, source: if s.path == "joky/list" { source } else { s.source },
                reexport_imports: s.reexport_imports, implicit: s.implicit,
            }).collect();
            StandardLibrary::from_sources(&definitions).unwrap()
        };
    }
    LIBRARY.with(Clone::clone)
}

// Seed production iterator state at the boundary without iterating 2^64 items.
#[cfg(test)]
pub(crate) fn iter_test_library() -> StandardLibrary {
    const SOURCE: &str = concat!(
        include_str!("../../stdlib/iter.jk"),
        r#"
pub fn test_enumerate_max<I: IntoIterator>(input: I) -> Enumerate<I.IntoIter> {
    Enumerate { source: IntoIterator.into_iter(input), next_index: option.Some(18446744073709551615), done: false }
}
pub fn test_enumerate_shared_max<I: Copy + SharedIterator>(input: I) -> SharedEnumerate<I> {
    SharedEnumerate { source: input, next_index: option.Some(18446744073709551615), done: false }
}
"#
    );
    thread_local! {
        static LIBRARY: StandardLibrary = {
            let definitions: Vec<_> = SOURCES.iter().map(|s| SourceDefinition {
                kind: s.kind, path: s.path, source: if s.path == "joky/iter" { SOURCE } else { s.source },
                reexport_imports: s.reexport_imports, implicit: s.implicit,
            }).collect();
            StandardLibrary::from_sources(&definitions).unwrap()
        };
    }
    LIBRARY.with(Clone::clone)
}

// TCP probes exercise buffered terminal states with the production methods.
#[cfg(test)]
pub(crate) fn tcp_test_library() -> StandardLibrary {
    use std::sync::OnceLock;
    static SOURCE: OnceLock<String> = OnceLock::new();
    thread_local! {
        static LIBRARY: StandardLibrary = {
            let source = SOURCE.get_or_init(|| format!("{}\n{}", include_str!("../../stdlib/tcp.jk"), include_str!("../../../tests/fixtures/buffered_tcp_invariants.jk")));
            let definitions: Vec<_> = SOURCES.iter().map(|s| SourceDefinition {
                kind: s.kind, path: s.path, source: if s.path == "joky/tcp" { source } else { s.source },
                reexport_imports: s.reexport_imports, implicit: s.implicit,
            }).collect();
            StandardLibrary::from_sources(&definitions).unwrap()
        };
    }
    LIBRARY.with(Clone::clone)
}

#[cfg(not(joky_bootstrap))]
include!(concat!(env!("OUT_DIR"), "/stdlib-index.rs"));

#[cfg(not(joky_bootstrap))]
fn load_prelude_module(path: &str) -> Option<SourceModule> {
    prelude_image(path).map(crate::core::image::Reader::decode)
}

#[cfg(joky_bootstrap)]
fn load_prelude_module(_: &str) -> Option<SourceModule> {
    None
}

#[cfg(joky_bootstrap)]
pub fn write_prelude_image(out: &std::path::Path) {
    use crate::core::image::{Image, Writer};
    use std::fmt::Write;
    let registry = TypeRegistry::new().with_prelude(false);
    let mut library = StandardLibrary::default();
    library
        .load(PRELUDE, SOURCES, |_| None, &registry, &mut Vec::new())
        .expect("valid embedded prelude");
    let mut index =
        String::from("fn prelude_image(path: &str) -> Option<&'static [u8]> { match path {\n");
    for (number, (path, module)) in library.modules.iter().enumerate() {
        let mut writer = Writer::default();
        module.as_ref().write(&mut writer);
        let name = format!("std-{number}.bin");
        std::fs::write(out.join(&name), writer.bytes).unwrap();
        writeln!(index, "{path:?} => Some(include_bytes!({name:?})),").unwrap();
    }
    index.push_str("_ => None, } }");
    std::fs::write(out.join("stdlib-index.rs"), index).unwrap();
    let base = crate::core::types::fresh_type_id().max(crate::SourceFile::new("", "").id().raw());
    std::fs::write(out.join("stdlib-id-base.rs"), base.to_string()).unwrap();
}
