# Vendored frontend dependencies

- Vue 3.5.21 production global build, MIT License: https://github.com/vuejs/core
- CodeMirror 5.65.16, MIT License: https://github.com/codemirror/codemirror5

These exact distribution files are embedded so the SubHub management UI does not depend on third-party CDNs at runtime. Their versions are also pinned in `package-lock.json`, and the web build verifies the embedded files by SHA-256.

Tailwind CSS 3.4.17 and Vue compiler-dom 3.5.21 are pinned build-time dependencies under the MIT License. Node dependencies are not needed by a running SubHub server.
