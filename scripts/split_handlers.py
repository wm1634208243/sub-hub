#!/usr/bin/env python3
"""One-off helper: split system_handlers.rs into focused modules."""
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1] / "src" / "api"
src = (ROOT / "system_handlers.rs").read_text()
lines = src.splitlines(keepends=True)

def slice_1based(start: int, end: int) -> str:
    return "".join(lines[start - 1 : end])


system_versions = '''use axum::{
    extract::Query,
    response::Json,
};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

''' + slice_1based(13, 54) + "\n" + slice_1based(70, 1034)

system_update_header = '''use crate::api::auth_handlers::{check_admin, AppState};
use axum::{
    extract::State,
    http::{HeaderMap, StatusCode},
    response::Json,
};
use serde::Deserialize;
use sha2::{Digest, Sha256};
use std::net::{IpAddr, SocketAddr};
use std::time::Duration;

'''

system_update = system_update_header + slice_1based(1036, 1383)

system_handlers_new = '''use crate::api::auth_handlers::{check_admin, AppState};
use axum::{
    extract::State,
    http::{HeaderMap, StatusCode},
    response::Json,
};

''' + slice_1based(56, 68) + "\n" + slice_1based(1385, 1484)

# update_tests module stays at end of system_update
update_tests = slice_1based(1486, len(lines))
system_update += "\n" + update_tests

(ROOT / "system_versions.rs").write_text(system_versions)
(ROOT / "system_update.rs").write_text(system_update)
(ROOT / "system_handlers.rs").write_text(system_handlers_new)