use cfn_guard::{run_checks, ValidateInput};
use wasm_bindgen::prelude::*;

/// Validate a CloudFormation template (YAML or JSON) against cfn-guard rules.
/// Returns the JSON report string produced by cfn-guard.
#[wasm_bindgen]
pub fn validate_cfn(
    template_content: &str,
    template_file_name: &str,
    rules_content: &str,
    rules_file_name: &str,
    verbose: bool,
) -> Result<String, JsValue> {
    let data = ValidateInput {
        content: template_content,
        file_name: template_file_name,
    };
    let rules = ValidateInput {
        content: rules_content,
        file_name: rules_file_name,
    };

    run_checks(data, rules, verbose).map_err(|err| JsValue::from_str(&err.to_string()))
}
