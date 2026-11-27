#![forbid(unsafe_code)]

use std::collections::HashMap;
use serde::{Deserialize, Serialize};
use thiserror::Error;

#[derive(Debug, Error, PartialEq, Eq)]
pub enum ExcalidrawError {
    #[error("file type must be 'excalidraw'")]
    InvalidFileType,
    #[error("unknown element type '{0}'")]
    UnknownElementType(String),
    #[error("element id cannot be empty")]
    EmptyElementId,
    #[error("JSON error: {0}")]
    Json(String),
}

/// Supported Excalidraw element types.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum ElementType {
    Rectangle,
    Ellipse,
    Diamond,
    Text,
    Arrow,
    Line,
    FreeDrawing,
}

impl ElementType {
    pub fn from_str(s: &str) -> Result<Self, ExcalidrawError> {
        match s {
            "rectangle" => Ok(Self::Rectangle),
            "ellipse" => Ok(Self::Ellipse),
            "diamond" => Ok(Self::Diamond),
            "text" => Ok(Self::Text),
            "arrow" => Ok(Self::Arrow),
            "line" => Ok(Self::Line),
            "freedrawing" | "freedraw" => Ok(Self::FreeDrawing),
            other => Err(ExcalidrawError::UnknownElementType(other.to_string())),
        }
    }
}

/// An individual element in an Excalidraw diagram.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ExcalidrawElement {
    pub id: String,
    pub element_type: ElementType,
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
    pub stroke_color: String,
    pub fill_style: String,
}

impl ExcalidrawElement {
    pub fn validate(&self) -> Result<(), ExcalidrawError> {
        if self.id.trim().is_empty() {
            return Err(ExcalidrawError::EmptyElementId);
        }
        Ok(())
    }
}

/// A parsed Excalidraw file.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExcalidrawFile {
    pub file_type: String,
    pub version: u32,
    pub source: String,
    pub elements: Vec<ExcalidrawElement>,
    pub app_state: HashMap<String, serde_json::Value>,
}

impl ExcalidrawFile {
    pub fn validate(&self) -> Result<(), ExcalidrawError> {
        if self.file_type != "excalidraw" {
            return Err(ExcalidrawError::InvalidFileType);
        }
        for el in &self.elements {
            el.validate()?;
        }
        Ok(())
    }

    pub fn from_json(json: &str) -> Result<Self, ExcalidrawError> {
        serde_json::from_str(json).map_err(|e| ExcalidrawError::Json(e.to_string()))
    }

    pub fn element_count_by_type(&self) -> HashMap<String, usize> {
        let mut counts = HashMap::new();
        for el in &self.elements {
            let key = format!("{:?}", el.element_type).to_lowercase();
            *counts.entry(key).or_insert(0) += 1;
        }
        counts
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_file() -> ExcalidrawFile {
        ExcalidrawFile {
            file_type: "excalidraw".to_string(),
            version: 2,
            source: "sigmaos".to_string(),
            elements: vec![
                ExcalidrawElement {
                    id: "el-1".to_string(),
                    element_type: ElementType::Rectangle,
                    x: 0.0, y: 0.0, width: 100.0, height: 50.0,
                    stroke_color: "#000000".to_string(),
                    fill_style: "solid".to_string(),
                },
                ExcalidrawElement {
                    id: "el-2".to_string(),
                    element_type: ElementType::Text,
                    x: 10.0, y: 10.0, width: 80.0, height: 20.0,
                    stroke_color: "#000000".to_string(),
                    fill_style: "none".to_string(),
                },
            ],
            app_state: HashMap::new(),
        }
    }

    #[test]
    fn test_valid_file_validates_aaa() {
        // Arrange
        let file = sample_file();

        // Act
        let result = file.validate();

        // Assert
        assert!(result.is_ok());
    }

    #[test]
    fn test_invalid_file_type_aaa() {
        // Arrange
        let mut file = sample_file();
        file.file_type = "json".to_string();

        // Act
        let result = file.validate();

        // Assert
        assert_eq!(result, Err(ExcalidrawError::InvalidFileType));
    }

    #[test]
    fn test_element_count_by_type_aaa() {
        // Arrange
        let file = sample_file();

        // Act
        let counts = file.element_count_by_type();

        // Assert
        assert_eq!(counts.get("rectangle").copied(), Some(1));
        assert_eq!(counts.get("text").copied(), Some(1));
    }
}
