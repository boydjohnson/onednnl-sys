use std::{env, path::PathBuf};

fn main() {
    if !cfg!(feature = "bindings") {
        if let Ok(_) = pkg_config::probe_library("dnnl") {
            let bindings = bindgen::Builder::default()
                .header("wrapper.h")
                .parse_callbacks(Box::new(bindgen::CargoCallbacks::new()))
                .allowlist_item("dnnl_.*|DNNL_.*|BUILD_.*")
                .constified_enum_module("dnnl_.*")
                .generate_comments(true)
                .clang_arg("-fretain-comments-from-system-headers")
                .generate()
                .unwrap();

            let out_path = PathBuf::from(env::var("OUT_DIR").unwrap());
            bindings
                .write_to_file(out_path.join("bindings.rs"))
                .expect("Couldn't write bindings!");

            if cfg!(feature = "opencl-gpu-runtime") {
                let bindings = bindgen::Builder::default()
                .header("wrapper_cl_interop.h")
                .parse_callbacks(Box::new(bindgen::CargoCallbacks::new()))
                .allowlist_item("dnnl_ocl.*")
                .allowlist_var("CL_.*")
                .constified_enum_module("dnnl_.*")
                .allowlist_function(
                    "cl.*Context|clGetPlatform.*|clGetDevice.*|cl.*CommandQueue|cl.*Buffer|clCreateImage2D|clCreateImage3D",
                )
                .raw_line("use crate::*;")
                .blocklist_type("dnnl_engine_t|dnnl_engine|dnnl_status_t|dnnl_memory|dnnl_memory_t|dnnl_primitive|const_dnnl_primitive_t|dnnl_exec_arg_t|dnnl_memory_desc|const_dnnl_memory_desc_t|dnnl_stream|dnnl_stream_t|const_dnnl_memory_t")
                .generate_comments(true)
                .clang_arg("-fretain-comments-from-system-headers")
                .clang_args(opencl_include_dir().map(|dir| format!("-I{}", dir.display())))
                .generate()
                .unwrap();

                let out_path = PathBuf::from(env::var("OUT_DIR").unwrap());
                bindings
                    .write_to_file(out_path.join("ocl_bindings.rs"))
                    .expect("Couldn't write bindings!");
                println!("cargo:rustc-link-lib=OpenCL");
            }

            if cfg!(feature = "sycl-gpu-runtime") {
                let bindings = bindgen::Builder::default()
                .header("wrapper_sycl_interop.h")
                .parse_callbacks(Box::new(bindgen::CargoCallbacks::new()))
                .allowlist_item("dnnl_sycl.*")
                .constified_enum_module("dnnl_.*")
                .blocklist_type("dnnl_engine_t|dnnl_engine|dnnl_status_t|dnnl_memory|dnnl_memory_t|dnnl_primitive|const_dnnl_primitive_t|dnnl_exec_arg_t|dnnl_memory_desc|const_dnnl_memory_desc_t|dnnl_stream|dnnl_stream_t|const_dnnl_memory_t")
                .generate_comments(true)
                .raw_line("use crate::*;")
                .clang_arg("-fretain-comments-from-system-headers")
                .generate()
                .unwrap();

                let out_path = PathBuf::from(env::var("OUT_DIR").unwrap());
                bindings
                    .write_to_file(out_path.join("sycl_bindings.rs"))
                    .expect("Couldn't write bindings!");
            }
        } else {
            todo!("Build static oneDNN");
        }
    } else {
        warn_if_older_onednn();
    }

    println!("cargo:rustc-link-lib=dnnl");
}

/// The directory that holds `CL/cl.h` in the oneAPI compiler named by
/// `CMPLR_ROOT` (set by `setvars.sh`), or in `/opt/intel/oneapi/compiler/latest`.
/// Older compilers keep the OpenCL headers in `include/sycl/CL`; 2026.2 has
/// them in `include/CL`. `None` leaves clang to search its default paths,
/// such as `/usr/include` for the system OpenCL headers.
fn opencl_include_dir() -> Option<PathBuf> {
    println!("cargo:rerun-if-env-changed=CMPLR_ROOT");
    let root = env::var_os("CMPLR_ROOT")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("/opt/intel/oneapi/compiler/latest"));
    ["include", "include/sycl"]
        .into_iter()
        .map(|dir| root.join(dir))
        .find(|dir| dir.join("CL/cl.h").is_file())
}

/// With the `bindings` feature, warns when the oneDNN that pkg-config finds is
/// older than the headers `src/bindings/bindings.rs` was generated from. Finding
/// no oneDNN at all (as on docs.rs) is fine: there is nothing to compare.
fn warn_if_older_onednn() {
    println!("cargo:rerun-if-changed=src/bindings/bindings.rs");
    let path =
        PathBuf::from(env::var("CARGO_MANIFEST_DIR").unwrap()).join("src/bindings/bindings.rs");
    let Some(generated) = std::fs::read_to_string(path)
        .ok()
        .and_then(|src| Some((version_const(&src, "MAJOR")?, version_const(&src, "MINOR")?)))
    else {
        return;
    };
    let Ok(lib) = pkg_config::Config::new()
        .cargo_metadata(false)
        .probe("dnnl")
    else {
        return;
    };
    let mut parts = lib.version.split('.').map(str::parse::<u32>);
    let (Some(Ok(major)), Some(Ok(minor))) = (parts.next(), parts.next()) else {
        return;
    };
    if (major, minor) < generated {
        println!(
            "cargo:warning=the `bindings` feature was generated from oneDNN {}.{}, but pkg-config found oneDNN {}: calling a function added after {} will fail to link",
            generated.0, generated.1, lib.version, lib.version
        );
    }
}

/// Reads `DNNL_VERSION_<part>` from the pregenerated bindings.
fn version_const(src: &str, part: &str) -> Option<u32> {
    let prefix = format!("pub const DNNL_VERSION_{part}: u32 = ");
    src.lines()
        .find_map(|line| line.strip_prefix(prefix.as_str()))?
        .trim_end_matches(';')
        .parse()
        .ok()
}
