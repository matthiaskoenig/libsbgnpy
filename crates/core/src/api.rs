//! Thin transport shared by the Python and JavaScript bindings.
use crate::*;
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(tag = "op", rename_all = "snake_case", deny_unknown_fields)]
enum Request {
    Build {
        id: String,
        language: String,
        steps: Vec<builder::Step>,
    },
    NewDocument {
        id: String,
        language: String,
    },
    LanguageOf {
        version: Option<String>,
        language: Option<String>,
    },
    RenderFromExtension {
        extensions: Vec<String>,
    },
    Read {
        xml: String,
    },
    Write {
        document: Document,
    },
    ReadRender {
        xml: String,
    },
    WriteRender {
        document: RenderInformation,
    },
    Upconvert {
        xml: String,
    },
    Validate {
        xml: String,
    },
    ValidateSchema {
        xml: String,
    },
    ValidateRender {
        xml: String,
    },
    ValidateSchematron {
        xml: String,
    },
    Check {
        xml: String,
    },
    Specifications,
}

fn success(value: impl Serialize) -> Result<String, String> {
    #[derive(Serialize)]
    struct Response<T> {
        ok: bool,
        result: T,
    }
    serde_json::to_string(&Response {
        ok: true,
        result: value,
    })
    .map_err(|e| e.to_string())
}

fn run(json: &str) -> Result<String, String> {
    use Request::*;
    match serde_json::from_str(json).map_err(|e| e.to_string())? {
        Build {
            id,
            language,
            steps,
        } => success(builder::build(&id, &language, steps)?),
        NewDocument { id, language } => success(Document::new(id, &language)?),
        LanguageOf { version, language } => {
            success(language_of(version.as_deref(), language.as_deref()))
        }
        RenderFromExtension { extensions } => success(render_from_extension(&extensions)?),
        Read { xml } => success(read(&xml)?),
        Write { document } => success(write(&document)?),
        ReadRender { xml } => success(read_render(&xml)?),
        WriteRender { document } => success(write_render(&document)?),
        Upconvert { xml } => success(upconvert(&xml)?),
        Validate { xml } => success(validate(&xml)),
        ValidateSchema { xml } => success(validate_schema(&xml)),
        ValidateRender { xml } => success(validate_render(&xml)),
        ValidateSchematron { xml } => success(validate_schematron(&xml)),
        Check { xml } => success(check(&xml)),
        Specifications => success(specifications()),
    }
}

/// Run one JSON operation. Errors are returned as data on both binding targets.
pub fn request(json: &str) -> String {
    run(json).unwrap_or_else(|error| serde_json::json!({"ok":false,"error":error}).to_string())
}
