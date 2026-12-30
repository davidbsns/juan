use std::collections::HashMap;

use juan_ast::{FunctionDecl, ParsedModule, TypeRef};
use juan_diagnostics::error::SpannedError;
use juan_types::{FunctionSignature, Type};

use crate::{
    FunctionId, SemanticFunction, SemanticModule,
    error::{SemaError, SemaResult},
    func_analyzer::FunctionAnalyzer,
};

pub struct Analyzer<'a> {
    module: &'a ParsedModule,
    src: &'a str,
    functions: HashMap<&'a str, FunctionId>,
    signatures: Vec<FunctionSignature>,
}

impl<'a> Analyzer<'a> {
    pub fn new(module: &'a ParsedModule, src: &'a str) -> Self {
        Self {
            module,
            src,
            functions: HashMap::new(),
            signatures: Vec::new(),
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
        })
    }

    fn analyze_functions(&self) -> SemaResult<Vec<SemanticFunction>> {
        let mut functions = Vec::with_capacity(self.module.functions.len());

        for (func, signature) in self.module.functions.iter().zip(&self.signatures) {
            let mut analyzer = FunctionAnalyzer::new(
                &self.module.tree,
                self.src,
                &self.functions,
                &self.signatures,
            );

            analyzer.analyze(func)?;

            functions.push(analyzer.finish(signature.clone()));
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

            self.functions
                .insert(name, FunctionId(self.signatures.len() as u32));

            let signature = self.resolve_signature(function)?;

            self.signatures.push(signature);
        }

        Ok(())
    }

    fn resolve_type(&self, type_ref: &TypeRef, src: &str) -> SemaResult<Type> {
        match type_ref.name.text(src) {
            "i32" => Ok(Type::I32),
            "bool" => Ok(Type::Bool),
            unknown => Err(SpannedError {
                kind: SemaError::UnknownType(unknown.to_owned()),
                span: type_ref.name,
            }),
        }
    }

    fn resolve_signature(&self, func: &FunctionDecl) -> SemaResult<FunctionSignature> {
        let parameter_types = func
            .params
            .iter()
            .map(|param| self.resolve_type(&param.ty, self.src))
            .collect::<Result<Vec<_>, _>>()?;

        let return_type = match &func.return_type {
            Some(ty) => self.resolve_type(ty, self.src)?,
            None => Type::Unit,
        };

        Ok(FunctionSignature {
            parameter_types,
            return_type,
        })
    }
}
