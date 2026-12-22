// SPDX-License-Identifier: AGPL-3.0-only
use cxx_qt_build::{CxxQtBuilder, QmlFile, QmlModule};

fn main() {
    let singletons = ["App", "Theme"].map(|n| QmlFile::from(format!("qml/{n}.qml")).singleton(true));
    let mut parts: Vec<_> = std::fs::read_dir("qml")
        .expect("qml klasörü")
        .map(|e| e.expect("qml dosyası").file_name().into_string().expect("dosya adı"))
        .filter(|n| n.ends_with(".qml") && !["App.qml", "Theme.qml"].contains(&n.as_str()))
        .collect();
    parts.sort();
    println!("cargo::rerun-if-changed=qml");
    println!("cargo::rerun-if-changed=src/icon.h");
    let parts = parts.iter().map(|n| QmlFile::from(format!("qml/{n}")));
    CxxQtBuilder::new_qml_module(QmlModule::new("MS963WB").qml_files(singletons.into_iter().chain(parts)))
        .qt_module("Quick")
        .qt_module("QuickControls2")
        .files(["src/bridge.rs"])
        .include_dir("src")
        .build();
}
