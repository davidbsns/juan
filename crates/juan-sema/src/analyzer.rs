use std::collections::HashMap;

use index_vec::IndexVec;
use juan_ast::{FunctionDecl, ParsedModule};
use juan_diagnostics::error::SpannedError;
use juan_span::{Interner, Symbol};
use juan_types::{FunctionSignature, PrimitiveTypes, TypeTable};

use crate::{
    FunctionId, SemanticFunction, SemanticModule,
    context::AnalysisContext,
    error::{SemaError, SemaResult},
    func_analyzer::FunctionAnalyzer,
    type_resolver::TypeResolver,
};

pub struct Analyzer<'ast, 'i> {
    module: &'ast ParsedModule,
    interner: &'i Interner,

    types: TypeTable,
    primitives: PrimitiveTypes,
    resolver: TypeResolver<'i>,

    functions: HashMap<Symbol, FunctionId>,
    signatures: IndexVec<FunctionId, FunctionSignature>,
}

impl<'ast, 'i> Analyzer<'ast, 'i> {
    pub fn new(module: &'ast ParsedModule, interner: &'i mut Interner) -> Self {
        let mut types = TypeTable::new();
        let primitives = PrimitiveTypes::new(&mut types);

        let names = primitives
            .iter()
            .map(|(name, id)| (interner.intern(name), id))
            .collect();

        let resolver = TypeResolver::new(names, interner);

        Self {
            module,
            interner,

            types,
            primitives,
            resolver,

            functions: HashMap::new(),
            signatures: IndexVec::new(),
        }
    }

    pub fn analyze(mut self) -> SemaResult<SemanticModule<'ast>> {
        self.collect_functions()?;

        let functions = self.analyze_functions()?;

        Ok(SemanticModule {
            ast: self.module,
            functions,
            lookup: self.functions,
            types: self.types,
        })
    }

    fn analyze_functions(&self) -> SemaResult<IndexVec<FunctionId, SemanticFunction>> {
        let mut functions = IndexVec::with_capacity(self.module.functions.len());

        let ctx = AnalysisContext {
            ast: &self.module.tree,
            types: &self.types,
            primitives: &self.primitives,
            resolver: &self.resolver,
            functions: &self.functions,
            signatures: &self.signatures,
            interner: self.interner,
        };

        for (func, signature) in self.module.functions.iter().zip(&self.signatures) {
            let mut analyzer = FunctionAnalyzer::new(&ctx);

            analyzer.analyze(func, signature)?;

            functions.push(analyzer.writeback(func.body, signature.clone())?);
        }

        Ok(functions)
    }

    fn collect_functions(&mut self) -> SemaResult<()> {
        for function in self.module.functions.iter() {
            let name = &function.name.symbol;
            if self.functions.contains_key(name) {
                return Err(SpannedError {
                    kind: SemaError::DuplicateFunctionName(self.interner.resolve(*name).to_owned()),
                    span: function.name.span,
                });
            }

            let signature = self.resolve_signature(function)?;

            let id = self.signatures.push(signature);
            self.functions.insert(*name, id);
        }

        Ok(())
    }

    fn resolve_signature(&self, func: &FunctionDecl) -> SemaResult<FunctionSignature> {
        let parameter_types = func
            .params
            .iter()
            .map(|param| self.resolver.resolve_type(&param.ty))
            .collect::<Result<Vec<_>, _>>()?;

        let return_type = match &func.return_type {
            Some(ty) => self.resolver.resolve_type(ty)?,
            None => self.primitives.unit,
        };

        Ok(FunctionSignature {
            parameter_types,
            return_type,
        })
    }
}
