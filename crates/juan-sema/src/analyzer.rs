use std::collections::HashMap;

use index_vec::IndexVec;
use juan_ast::{FunctionDecl, ParsedModule};
use juan_diagnostics::error::SpannedError;
use juan_types::{FunctionSignature, PrimitiveTypes, TypeTable};

use crate::{
    FunctionId, SemanticFunction, SemanticModule,
    context::AnalysisContext,
    error::{SemaError, SemaResult},
    func_analyzer::FunctionAnalyzer,
    type_resolver::TypeResolver,
};

pub struct Analyzer<'a> {
    module: &'a ParsedModule,
    src: &'a str,

    types: TypeTable,
    primitives: PrimitiveTypes,
    resolver: TypeResolver,

    functions: HashMap<&'a str, FunctionId>,
    signatures: IndexVec<FunctionId, FunctionSignature>,
}

impl<'a> Analyzer<'a> {
    pub fn new(module: &'a ParsedModule, src: &'a str) -> Self {
        let mut types = TypeTable::new();
        let primitives = PrimitiveTypes::new(&mut types);
        let resolver = TypeResolver::new(&primitives);

        Self {
            module,
            src,

            types,
            primitives,
            resolver,

            functions: HashMap::new(),
            signatures: IndexVec::new(),
        }
    }

    pub fn analyze(mut self) -> SemaResult<SemanticModule<'a>> {
        self.collect_functions()?;

        let functions = self.analyze_functions()?;

        let lookup = self
            .functions
            .into_iter()
            .map(|(name, id)| (name.to_owned(), id))
            .collect();

        Ok(SemanticModule {
            ast: self.module,
            functions,
            lookup,
            types: self.types,
        })
    }

    fn analyze_functions(&self) -> SemaResult<IndexVec<FunctionId, SemanticFunction>> {
        let mut functions = IndexVec::with_capacity(self.module.functions.len());

        let ctx = AnalysisContext {
            ast: &self.module.tree,
            src: self.src,
            types: &self.types,
            primitives: &self.primitives,
            resolver: &self.resolver,
            functions: &self.functions,
            signatures: &self.signatures,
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
            let name = function.name.text(self.src);
            if self.functions.contains_key(name) {
                return Err(SpannedError {
                    kind: SemaError::DuplicateFunctionName(name.to_string()),
                    span: function.name,
                });
            }

            let signature = self.resolve_signature(function)?;

            let id = self.signatures.push(signature);
            self.functions.insert(name, id);
        }

        Ok(())
    }

    fn resolve_signature(&self, func: &FunctionDecl) -> SemaResult<FunctionSignature> {
        let parameter_types = func
            .params
            .iter()
            .map(|param| self.resolver.resolve_type(&param.ty, self.src))
            .collect::<Result<Vec<_>, _>>()?;

        let return_type = match &func.return_type {
            Some(ty) => self.resolver.resolve_type(ty, self.src)?,
            None => self.primitives.unit,
        };

        Ok(FunctionSignature {
            parameter_types,
            return_type,
        })
    }
}
