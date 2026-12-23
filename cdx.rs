#[cfg(panic = "abort")]
mod unwind_stubs {
    #[rustfmt::skip] #[unsafe(no_mangle)] pub extern "C" fn _Unwind_Backtrace              () -> ! { unsafe { core::hint::unreachable_unchecked() } }
    #[rustfmt::skip] #[unsafe(no_mangle)] pub extern "C" fn _Unwind_GetDataRelBase         () -> ! { unsafe { core::hint::unreachable_unchecked() } }
    #[rustfmt::skip] #[unsafe(no_mangle)] pub extern "C" fn _Unwind_GetIP                  () -> ! { unsafe { core::hint::unreachable_unchecked() } }
    #[rustfmt::skip] #[unsafe(no_mangle)] pub extern "C" fn _Unwind_GetIPInfo              () -> ! { unsafe { core::hint::unreachable_unchecked() } }
    #[rustfmt::skip] #[unsafe(no_mangle)] pub extern "C" fn _Unwind_GetLanguageSpecificData() -> ! { unsafe { core::hint::unreachable_unchecked() } }
    #[rustfmt::skip] #[unsafe(no_mangle)] pub extern "C" fn _Unwind_GetRegionStart         () -> ! { unsafe { core::hint::unreachable_unchecked() } }
    #[rustfmt::skip] #[unsafe(no_mangle)] pub extern "C" fn _Unwind_GetTextRelBase         () -> ! { unsafe { core::hint::unreachable_unchecked() } }
    #[rustfmt::skip] #[unsafe(no_mangle)] pub extern "C" fn _Unwind_Resume                 () -> ! { unsafe { core::hint::unreachable_unchecked() } }
    #[rustfmt::skip] #[unsafe(no_mangle)] pub extern "C" fn _Unwind_SetGR                  () -> ! { unsafe { core::hint::unreachable_unchecked() } }
    #[rustfmt::skip] #[unsafe(no_mangle)] pub extern "C" fn _Unwind_SetIP                  () -> ! { unsafe { core::hint::unreachable_unchecked() } }
}

#[derive(Debug, deser::Serialize, deser::Deserialize)]
#[deser(skip_serializing_optionals)]
struct Tool<'a> {
    #[deser(as = Option<deser::adapters::Borrowed>, rename = "type")]
    kind: Option<std::borrow::Cow<'a, str>>,
    #[deser(as = Option<deser::adapters::Borrowed>)]
    author: Option<std::borrow::Cow<'a, str>>,
    #[deser(as = Option<deser::adapters::Borrowed>)]
    vendor: Option<std::borrow::Cow<'a, str>>,
    #[deser(as = Option<deser::adapters::Borrowed>)]
    group: Option<std::borrow::Cow<'a, str>>,
    #[deser(as = deser::adapters::Borrowed)]
    name: std::borrow::Cow<'a, str>,
    #[deser(as = deser::adapters::Borrowed)]
    version: std::borrow::Cow<'a, str>,
    #[deser(as = Option<deser::adapters::Borrowed>)]
    description: Option<std::borrow::Cow<'a, str>>,
    licenses: Option<Box<[License<'a>]>>,
    #[deser(rename = "externalReferences")]
    external_references: Option<Box<[ExternalReference<'a>]>>,
    #[deser(flatten)]
    other_fields: Option<deser::de::Recording>,
}

#[derive(Debug, deser::Serialize, deser::Deserialize)]
struct ToolComponents<'a> {
    components: Box<[Tool<'a>]>,
    #[deser(flatten)]
    other_fields: Option<deser::de::Recording>,
}

#[derive(Debug, deser::Serialize, deser::Deserialize)]
#[deser(untagged)]
enum Tools<'a> {
    Tools(Box<[Tool<'a>]>),
    Components(ToolComponents<'a>),
}

#[derive(Clone, Debug, deser::Serialize, deser::Deserialize)]
struct Hash<'a> {
    #[deser(as = deser::adapters::Borrowed)]
    alg: std::borrow::Cow<'a, str>,
    #[deser(as = deser::adapters::Borrowed)]
    content: std::borrow::Cow<'a, str>,
    #[deser(flatten)]
    other_fields: Option<deser::de::Recording>,
}

#[derive(Clone, Debug, deser::Serialize, deser::Deserialize)]
#[deser(skip_serializing_optionals)]
struct License<'a> {
    #[deser(as = Option<deser::adapters::Borrowed>)]
    name: Option<std::borrow::Cow<'a, str>>,
    #[deser(as = Option<deser::adapters::Borrowed>)]
    expression: Option<std::borrow::Cow<'a, str>>,
    #[deser(flatten)]
    other_fields: Option<deser::de::Recording>,
}

#[derive(Clone, Debug, deser::Serialize, deser::Deserialize)]
#[deser(skip_serializing_optionals)]
struct ExternalReference<'a> {
    #[deser(as = deser::adapters::Borrowed, rename = "type")]
    kind: std::borrow::Cow<'a, str>,
    #[deser(as = deser::adapters::Borrowed)]
    url: std::borrow::Cow<'a, str>,
    #[deser(as = Option<deser::adapters::Borrowed>)]
    comment: Option<std::borrow::Cow<'a, str>>,
    #[deser(flatten)]
    other_fields: Option<deser::de::Recording>,
}

#[derive(Clone, Debug, deser::Serialize, deser::Deserialize)]
#[deser(skip_serializing_optionals)]
struct Author<'a> {
    #[deser(as = deser::adapters::Borrowed)]
    name: std::borrow::Cow<'a, str>,
    #[deser(as = Option<deser::adapters::Borrowed>)]
    email: Option<std::borrow::Cow<'a, str>>,
    #[deser(flatten)]
    other_fields: Option<deser::de::Recording>,
}

#[derive(Clone, Debug, deser::Serialize, deser::Deserialize)]
#[deser(skip_serializing_optionals)]
struct Component<'a> {
    #[deser(as = deser::adapters::Borrowed, rename = "type")]
    kind: std::borrow::Cow<'a, str>,
    #[deser(as = deser::adapters::Borrowed, rename = "bom-ref")]
    bom_ref: std::borrow::Cow<'a, str>,
    #[deser(as = deser::adapters::Borrowed)]
    name: std::borrow::Cow<'a, str>,
    #[deser(as = Option<deser::adapters::Borrowed>)]
    version: Option<std::borrow::Cow<'a, str>>,
    #[deser(as = Option<deser::adapters::Borrowed>)]
    description: Option<std::borrow::Cow<'a, str>>,
    #[deser(as = Option<deser::adapters::Borrowed>)]
    scope: Option<std::borrow::Cow<'a, str>>,
    hashes: Option<Box<[Hash<'a>]>>,
    licenses: Option<Box<[License<'a>]>>,
    #[deser(as = Option<deser::adapters::Borrowed>)]
    cpe: Option<std::borrow::Cow<'a, str>>,
    #[deser(as = Option<deser::adapters::Borrowed>)]
    purl: Option<std::borrow::Cow<'a, str>>,
    #[deser(rename = "externalReferences")]
    external_references: Option<Box<[ExternalReference<'a>]>>,
    properties: Option<Box<[Property<'a>]>>,
    authors: Option<Box<[Author<'a>]>>,
    #[deser(flatten)]
    other_fields: Option<deser::de::Recording>,
}

#[derive(Clone, Debug, deser::Serialize, deser::Deserialize)]
struct Property<'a> {
    #[deser(as = deser::adapters::Borrowed)]
    name: std::borrow::Cow<'a, str>,
    #[deser(as = deser::adapters::Borrowed)]
    value: std::borrow::Cow<'a, str>,
    #[deser(flatten)]
    other_fields: Option<deser::de::Recording>,
}

#[derive(Debug, deser::Serialize, deser::Deserialize)]
#[deser(skip_serializing_optionals)]
struct Metadata<'a> {
    #[deser(as = deser::adapters::Borrowed)]
    timestamp: std::borrow::Cow<'a, str>,
    tools: Tools<'a>,
    component: Component<'a>,
    properties: Option<Box<[Property<'a>]>>,
    #[deser(flatten)]
    other_fields: Option<deser::de::Recording>,
}

#[derive(Clone, Debug, deser::Serialize, deser::Deserialize)]
#[deser(skip_serializing_optionals)]
struct Dependency<'a> {
    #[deser(as = deser::adapters::Borrowed, rename = "ref")]
    reference: std::borrow::Cow<'a, str>,
    #[deser(as = Option<std::collections::BTreeSet<deser::adapters::Borrowed>>, rename = "dependsOn")]
    depends_on: Option<std::collections::BTreeSet<std::borrow::Cow<'a, str>>>,
    #[deser(flatten)]
    other_fields: Option<deser::de::Recording>,
}

#[derive(Debug, deser::Serialize, deser::Deserialize)]
#[deser(skip_serializing_optionals)]
struct CycloneDX<'a> {
    #[deser(as = Option<deser::adapters::Borrowed>, rename = "$schema")]
    schema: Option<std::borrow::Cow<'a, str>>,
    #[deser(as = deser::adapters::Borrowed, rename = "bomFormat")]
    bom_format: std::borrow::Cow<'a, str>,
    #[deser(as = deser::adapters::Borrowed, rename = "specVersion")]
    spec_version: std::borrow::Cow<'a, str>,
    version: Option<i32>,
    #[deser(as = deser::adapters::Borrowed, rename = "serialNumber")]
    serial_number: std::borrow::Cow<'a, str>,
    metadata: Metadata<'a>,
    components: Box<[Component<'a>]>,
    dependencies: Option<Box<[Dependency<'a>]>>,
    #[deser(flatten)]
    other_fields: Option<deser::de::Recording>,
}

macro_rules! or_exit {
    ($opt:expr, $msg:expr) => {
        match $opt {
            Some(x) => x,
            None => {
                eprintln!($msg);
                return std::process::ExitCode::FAILURE;
            }
        }
    };
}

macro_rules! ok_or_exit {
    ($res:expr, $msg:expr) => {
        match $res {
            Ok(x) => x,
            Err(err) => {
                eprintln!($msg, err);
                return std::process::ExitCode::FAILURE;
            }
        }
    };
}

macro_rules! arg {
    ($args:expr, $msg:expr) => {
        or_exit!($args.next(), $msg)
    };
}

macro_rules! read_file {
    ($path:expr, $msg:expr) => {
        ok_or_exit!(std::fs::read($path), $msg)
    };
}

macro_rules! write_file {
    ($path:expr, $data:expr, $msg:expr) => {
        ok_or_exit!(std::fs::write($path, $data), $msg)
    };
}

macro_rules! parse_sbom {
    ($file_data:expr, $msg:expr) => {
        ok_or_exit!(deser_jsonc::from_slice($file_data), $msg)
    };
}

macro_rules! serialize_sbom {
    ($sbom:expr) => {
        deser_jsonc::to_string($sbom).unwrap()
    };
}

#[unsafe(naked)]
extern "C" fn trap() {
    core::arch::naked_asm!("ud2");
}

fn panic_hook(info: &std::panic::PanicHookInfo<'_>) {
    use std::io::Write as _;
    let mut w = std::io::stderr();
    _ = write!(w, "panic: {}", info.location().unwrap());
    if let Some(payload) = info.payload_as_str() {
        _ = writeln!(w, ": {payload}");
    } else {
        _ = writeln!(w);
    }
    trap();
}

fn flatten(sbom: &mut CycloneDX<'_>, bom_ref: &[u8]) {
    sbom.components = sbom
        .components
        .iter()
        .filter(|component| !component.bom_ref.as_bytes().starts_with(bom_ref))
        .cloned()
        .collect();
    let Some(dependencies) = &mut sbom.dependencies else {
        return;
    };
    let (purged, mut kept): (Vec<_>, Vec<_>) = std::mem::take(dependencies)
        .into_iter()
        .partition(|dependency| dependency.reference.as_bytes().starts_with(bom_ref));
    let purged_depends_on: std::collections::HashMap<_, _> = purged
        .into_iter()
        .map(|dependency| {
            (
                dependency.reference,
                dependency.depends_on.unwrap_or_default(),
            )
        })
        .collect();
    for dependency in &mut kept {
        let Some(depends_on) = &mut dependency.depends_on else {
            continue;
        };
        let mut pending: Vec<_> = std::mem::take(depends_on).into_iter().collect();
        let mut expanded = std::collections::HashSet::new();
        while let Some(reference) = pending.pop() {
            if !reference.as_bytes().starts_with(bom_ref) {
                depends_on.insert(reference);
            } else if let Some(transitive) = purged_depends_on.get(&reference)
                && expanded.insert(reference)
            {
                pending.extend(transitive.iter().cloned());
            }
        }
    }
    *dependencies = kept.into_boxed_slice();
}

fn merge<'a>(
    output: &mut CycloneDX<'a>,
    mut input: CycloneDX<'a>,
    bom_refs: &[std::ffi::OsString],
) -> Result<(), String> {
    let main = output.metadata.component.bom_ref.clone();
    let is_input_main = |bom_ref: &str| {
        bom_refs
            .iter()
            .any(|prefix| bom_ref.as_bytes().starts_with(prefix.as_encoded_bytes()))
    };
    if let Some(bom_ref) = bom_refs.iter().find(|prefix| {
        !input.components.iter().any(|component| {
            component
                .bom_ref
                .as_bytes()
                .starts_with(prefix.as_encoded_bytes())
        })
    }) {
        return Err(format!(
            "could not find bom ref {} in input",
            bom_ref.display()
        ));
    }
    let input_main_refs = input
        .components
        .iter()
        .filter(|component| is_input_main(&component.bom_ref))
        .map(|component| component.bom_ref.clone())
        .collect();
    let mut input_dependencies = input.dependencies.take().unwrap_or_default().into_vec();
    input_dependencies.push(Dependency {
        reference: main.clone(),
        depends_on: Some(input_main_refs),
        other_fields: None,
    });
    input.dependencies = Some(input_dependencies.into_boxed_slice());
    for bom_ref in bom_refs {
        flatten(&mut input, bom_ref.as_encoded_bytes());
    }

    let output_refs: std::collections::HashSet<&str> = output
        .components
        .iter()
        .map(|component| component.bom_ref.as_ref())
        .chain([main.as_ref()])
        .collect();
    if let Some(component) = input
        .components
        .iter()
        .find(|component| output_refs.contains(component.bom_ref.as_ref()))
    {
        return Err(format!(
            "bom ref {:?} is in both input and output",
            component.bom_ref
        ));
    }

    let input_dependencies = input.dependencies.take().unwrap_or_default().into_vec();
    let input_refs_with_dependency: std::collections::HashSet<&str> = input_dependencies
        .iter()
        .map(|dependency| dependency.reference.as_ref())
        .collect();
    let leaf_dependencies: Vec<Dependency> = input
        .components
        .iter()
        .filter(|component| !input_refs_with_dependency.contains(component.bom_ref.as_ref()))
        .map(|component| Dependency {
            reference: component.bom_ref.clone(),
            depends_on: None,
            other_fields: None,
        })
        .collect();

    let mut dependencies = output.dependencies.take().unwrap_or_default().into_vec();
    let main_index = if let Some(i) = dependencies
        .iter()
        .position(|dependency| dependency.reference == main)
    {
        i
    } else {
        dependencies.push(Dependency {
            reference: main.clone(),
            depends_on: None,
            other_fields: None,
        });
        dependencies.len() - 1
    };
    for dependency in input_dependencies.into_iter().chain(leaf_dependencies) {
        if dependency.reference == main {
            dependencies[main_index]
                .depends_on
                .get_or_insert_default()
                .extend(dependency.depends_on.into_iter().flatten());
        } else {
            dependencies.push(dependency);
        }
    }
    output.dependencies = Some(dependencies.into_boxed_slice());
    let mut components = std::mem::take(&mut output.components).into_vec();
    components.extend(input.components);
    output.components = components.into_boxed_slice();
    Ok(())
}

fn main() -> std::process::ExitCode {
    std::panic::set_hook(Box::new(panic_hook));
    let mut args = std::env::args_os();
    args.next(); // self
    let Some(command) = args.next() else {
        eprintln!("Usage: <command> <args...> (missing command)");
        return std::process::ExitCode::FAILURE;
    };
    match command.as_encoded_bytes() {
        b"add-edge" => {
            let file = arg!(
                args,
                "Usage: <\"add-edge\"> <file> <dependent> <dependency> (missing file)"
            );
            let file_data = read_file!(&file, "Could not read {file:?}: {}");
            let mut sbom: CycloneDX =
                parse_sbom!(file_data.as_slice(), "Could not parse {file:?}: {}");
            let dependent = arg!(
                args,
                "Usage: <\"add-edge\"> <file> <dependent> <dependency> (missing dependent)"
            );
            let dependency = arg!(
                args,
                "Usage: <\"add-edge\"> <file> <dependent> <dependency> (missing dependency)"
            );
            let dependency = sbom
                .components
                .iter()
                .find(|c| {
                    c.bom_ref
                        .as_bytes()
                        .starts_with(dependency.as_encoded_bytes())
                })
                .map(|c| c.bom_ref.to_string())
                .unwrap();
            let dependent = sbom
                .components
                .iter()
                .find(|c| {
                    c.bom_ref
                        .as_bytes()
                        .starts_with(dependent.as_encoded_bytes())
                })
                .map_or_else(
                    || sbom.metadata.component.bom_ref.to_string(),
                    |c| c.bom_ref.to_string(),
                );
            let dependent = if let Some(x) = sbom
                .dependencies
                .iter_mut()
                .flatten()
                .find(|dep| dep.reference == dependent)
            {
                x
            } else {
                let mut dependencies = sbom.dependencies.take().unwrap_or_default().into_vec();
                let len = dependencies.len();
                dependencies.push(Dependency {
                    reference: dependent.into(),
                    depends_on: None,
                    other_fields: None,
                });
                &mut sbom.dependencies.insert(dependencies.into_boxed_slice())[len]
            };
            dependent
                .depends_on
                .get_or_insert_default()
                .insert(dependency.into());
            let sbom = serialize_sbom!(&sbom);
            let file_d = file.display();
            write_file!(&file, &sbom, "Could not write {file_d}: {}");
            std::process::ExitCode::SUCCESS
        }
        b"add-from" => {
            let output_file = arg!(
                args,
                "Usage: <\"add-from\"> <output-file> <input-file> <bom-refs...> (missing output file)"
            );
            let output_file_data = read_file!(&output_file, "Could not read {output_file:?}: {}");
            let mut out_sbom: CycloneDX = parse_sbom!(
                output_file_data.as_slice(),
                "Could not parse {output_file:?}: {}"
            );
            let input_file = arg!(
                args,
                "Usage: <\"add-from\"> <output-file> <input-file> <bom-refs...> (missing input file)"
            );
            let input_file_data = read_file!(&input_file, "Could not read {input_file:?}: {}");
            let in_sbom: CycloneDX = parse_sbom!(
                input_file_data.as_slice(),
                "Could not parse {input_file:?}: {}"
            );
            while let Some(bom_ref) = args.next() {
                let input_file_d = input_file.display();
                let component = or_exit!(
                    in_sbom.components.iter().find(|component| component
                        .bom_ref
                        .as_bytes()
                        .starts_with(bom_ref.as_encoded_bytes())),
                    "Could not find bom ref {bom_ref:?} in {input_file_d}"
                );
                let mut components = out_sbom.components.to_vec();
                components.push(component.clone());
                out_sbom.components = components.into_boxed_slice();
                let main = out_sbom.metadata.component.bom_ref.as_ref();
                let mut dependencies = out_sbom.dependencies.take().unwrap_or_default().into_vec();
                let i = if let Some(i) = dependencies
                    .iter()
                    .position(|dependency| dependency.reference.starts_with(main))
                {
                    i
                } else {
                    dependencies.push(Dependency {
                        reference: out_sbom.metadata.component.bom_ref.clone(),
                        depends_on: None,
                        other_fields: None,
                    });
                    dependencies.len() - 1
                };
                let main_dep = &mut dependencies[i];
                if let None = main_dep.depends_on {
                    main_dep.depends_on = Some(std::collections::BTreeSet::new());
                }
                main_dep
                    .depends_on
                    .as_mut()
                    .unwrap()
                    .insert(std::borrow::Cow::Borrowed(component.bom_ref.as_ref()));
                dependencies.push(Dependency {
                    reference: component.bom_ref.clone(),
                    depends_on: None,
                    other_fields: None,
                });
                out_sbom.dependencies = Some(dependencies.into_boxed_slice());
            }
            let sbom = serialize_sbom!(&out_sbom);
            let output_file_d = output_file.display();
            write_file!(&output_file, &sbom, "Could not write {output_file_d}: {}");
            std::process::ExitCode::SUCCESS
        }
        b"add-mit" => {
            let file = arg!(
                args,
                "Usage: <\"add-mit\"> <file> <bom-refs...> (missing file)"
            );
            let file_data = read_file!(&file, "Could not read {file:?}: {}");
            let mut sbom: CycloneDX =
                parse_sbom!(file_data.as_slice(), "Could not parse {file:?}: {}");
            while let Some(bom_ref) = args.next() {
                let file_d = file.display();
                let (i, component) = or_exit!(
                    sbom.components
                        .iter()
                        .enumerate()
                        .find(|&(.., component)| component
                            .bom_ref
                            .as_bytes()
                            .starts_with(bom_ref.as_encoded_bytes())),
                    "Could not find bom ref {bom_ref:?} in {file_d}"
                );
                let mut component = component.clone();
                component.licenses.as_mut().unwrap()[0].expression =
                    Some(std::borrow::Cow::Borrowed("MIT"));
                component.licenses.as_mut().unwrap()[0].other_fields = None;
                sbom.components[i] = component;
            }
            let sbom = serialize_sbom!(&sbom);
            write_file!(&file, sbom, "Could not write {file:?}: {}");
            std::process::ExitCode::SUCCESS
        }
        b"flatten" => {
            let file = arg!(
                args,
                "Usage: <\"flatten\"> <file> <bom-refs...> (missing file)"
            );
            let file_data = read_file!(&file, "Could not read {file:?}: {}");
            let mut sbom: CycloneDX =
                parse_sbom!(file_data.as_slice(), "Could not parse {file:?}: {}");
            while let Some(bom_ref) = args.next() {
                flatten(&mut sbom, bom_ref.as_encoded_bytes());
            }
            let sbom = serialize_sbom!(&sbom);
            write_file!(&file, sbom, "Could not write {file:?}: {}");
            std::process::ExitCode::SUCCESS
        }
        b"merge" => {
            let output_file = arg!(
                args,
                "Usage: <\"merge\"> <output-file> <input-file> <bom-refs...> (missing output file)"
            );
            let output_file_data = read_file!(&output_file, "Could not read {output_file:?}: {}");
            let mut out_sbom: CycloneDX = parse_sbom!(
                output_file_data.as_slice(),
                "Could not parse {output_file:?}: {}"
            );
            let input_file = arg!(
                args,
                "Usage: <\"merge\"> <output-file> <input-file> <bom-refs...> (missing input file)"
            );
            let input_file_data = read_file!(&input_file, "Could not read {input_file:?}: {}");
            let in_sbom: CycloneDX = parse_sbom!(
                input_file_data.as_slice(),
                "Could not parse {input_file:?}: {}"
            );
            let bom_refs: Vec<_> = args.collect();
            if bom_refs.is_empty() {
                eprintln!(
                    "Usage: <\"merge\"> <output-file> <input-file> <bom-refs...> (missing bom refs)"
                );
                return std::process::ExitCode::FAILURE;
            }
            let input_file_d = input_file.display();
            let output_file_d = output_file.display();
            ok_or_exit!(
                merge(&mut out_sbom, in_sbom, &bom_refs),
                "Could not merge {input_file_d} into {output_file_d}: {}"
            );
            let sbom = serialize_sbom!(&out_sbom);
            write_file!(&output_file, &sbom, "Could not write {output_file_d}: {}");
            std::process::ExitCode::SUCCESS
        }
        _ => {
            eprintln!(
                "Usage: <command> <file> <bom-refs...> (unknown command: {})",
                command.display()
            );
            std::process::ExitCode::FAILURE
        }
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn round_trip_keeps_unmodeled_fields() {
        let input = r#"{"$schema":"http://cyclonedx.org/schema/bom-1.7.schema.json","bomFormat":"CycloneDX","specVersion":"1.7","version":1,"serialNumber":"urn:uuid:1","metadata":{"timestamp":"t","tools":{"components":[{"type":"application","name":"x","version":"1","hashes":[{"alg":"SHA-256","content":"aa"}]}],"services":[{"name":"svc"}]},"component":{"type":"application","bom-ref":"root","name":"root","hashes":[{"alg":"SHA-256","content":"bb","x-hash":"1"}],"externalReferences":[{"type":"vcs","url":"u","hashes":[{"alg":"MD5","content":"cc"}]}],"properties":[{"name":"p","value":"v","x":"y"}],"authors":[{"name":"a","phone":"123"}],"supplier":{"name":"Gapit"}},"lifecycles":[{"phase":"build"}]},"components":[{"type":"library","bom-ref":"lib","name":"lib","evidence":{"identity":[]},"components":[{"type":"file","bom-ref":"nested","name":"n"}]}],"dependencies":[{"ref":"root","dependsOn":["lib"],"provides":["x"]}],"compositions":[{"aggregate":"complete"}]}"#;
        let sbom: super::CycloneDX = deser_jsonc::from_slice(input.as_bytes()).unwrap();
        assert_eq!(deser_jsonc::to_string(&sbom).unwrap(), input);
    }

    #[test]
    fn flatten_keeps_dependencies_of_every_matched_component() {
        let input = r#"{"bomFormat":"CycloneDX","specVersion":"1.7","serialNumber":"urn:uuid:1","metadata":{"timestamp":"t","tools":[],"component":{"type":"application","bom-ref":"root","name":"root"}},"components":[{"type":"library","bom-ref":"crate-a","name":"a"},{"type":"library","bom-ref":"crate-b","name":"b"},{"type":"library","bom-ref":"x","name":"x"},{"type":"library","bom-ref":"y","name":"y"}],"dependencies":[{"ref":"root","dependsOn":["crate-a"]},{"ref":"crate-a","dependsOn":["crate-b","x"]},{"ref":"crate-b","dependsOn":["y"]},{"ref":"x"},{"ref":"y"}]}"#;
        let mut sbom: super::CycloneDX = deser_jsonc::from_slice(input.as_bytes()).unwrap();
        super::flatten(&mut sbom, b"crate-");
        assert_eq!(
            deser_jsonc::to_string(&sbom).unwrap(),
            r#"{"bomFormat":"CycloneDX","specVersion":"1.7","serialNumber":"urn:uuid:1","metadata":{"timestamp":"t","tools":[],"component":{"type":"application","bom-ref":"root","name":"root"}},"components":[{"type":"library","bom-ref":"x","name":"x"},{"type":"library","bom-ref":"y","name":"y"}],"dependencies":[{"ref":"root","dependsOn":["x","y"]},{"ref":"x"},{"ref":"y"}]}"#
        );
    }

    const MERGE_OUTPUT: &str = r#"{"bomFormat":"CycloneDX","specVersion":"1.7","serialNumber":"urn:uuid:1","metadata":{"timestamp":"t","tools":[],"component":{"type":"application","bom-ref":"root","name":"root"}},"components":[{"type":"library","bom-ref":"lib","name":"lib"}],"dependencies":[{"ref":"root","dependsOn":["lib"]},{"ref":"lib"}]}"#;

    #[test]
    fn merge_flattens_matched_input_components_into_output_main() {
        let input = r#"{"bomFormat":"CycloneDX","specVersion":"1.7","serialNumber":"urn:uuid:2","metadata":{"timestamp":"t","tools":[],"component":{"type":"file","bom-ref":"dir","name":"dir"}},"components":[{"type":"library","bom-ref":"app@1","name":"app"},{"type":"library","bom-ref":"x@1","name":"x"},{"type":"library","bom-ref":"y@1","name":"y"}],"dependencies":[{"ref":"app@1","dependsOn":["x@1"]},{"ref":"x@1","dependsOn":["y@1"]}]}"#;
        let mut output: super::CycloneDX =
            deser_jsonc::from_slice(MERGE_OUTPUT.as_bytes()).unwrap();
        let input: super::CycloneDX = deser_jsonc::from_slice(input.as_bytes()).unwrap();
        super::merge(&mut output, input, &["app@".into()]).unwrap();
        assert_eq!(
            deser_jsonc::to_string(&output).unwrap(),
            r#"{"bomFormat":"CycloneDX","specVersion":"1.7","serialNumber":"urn:uuid:1","metadata":{"timestamp":"t","tools":[],"component":{"type":"application","bom-ref":"root","name":"root"}},"components":[{"type":"library","bom-ref":"lib","name":"lib"},{"type":"library","bom-ref":"x@1","name":"x"},{"type":"library","bom-ref":"y@1","name":"y"}],"dependencies":[{"ref":"root","dependsOn":["lib","x@1"]},{"ref":"lib"},{"ref":"x@1","dependsOn":["y@1"]},{"ref":"y@1"}]}"#
        );
    }

    #[test]
    fn merge_rejects_unmatched_bom_ref() {
        let input = r#"{"bomFormat":"CycloneDX","specVersion":"1.7","serialNumber":"urn:uuid:2","metadata":{"timestamp":"t","tools":[],"component":{"type":"file","bom-ref":"dir","name":"dir"}},"components":[{"type":"library","bom-ref":"app@1","name":"app"}]}"#;
        let mut output: super::CycloneDX =
            deser_jsonc::from_slice(MERGE_OUTPUT.as_bytes()).unwrap();
        let input: super::CycloneDX = deser_jsonc::from_slice(input.as_bytes()).unwrap();
        assert!(super::merge(&mut output, input, &["other@".into()]).is_err());
    }

    #[test]
    fn merge_rejects_bom_ref_in_input_and_output() {
        let input = r#"{"bomFormat":"CycloneDX","specVersion":"1.7","serialNumber":"urn:uuid:2","metadata":{"timestamp":"t","tools":[],"component":{"type":"file","bom-ref":"dir","name":"dir"}},"components":[{"type":"library","bom-ref":"app@1","name":"app"},{"type":"library","bom-ref":"lib","name":"lib"}],"dependencies":[{"ref":"app@1","dependsOn":["lib"]}]}"#;
        let mut output: super::CycloneDX =
            deser_jsonc::from_slice(MERGE_OUTPUT.as_bytes()).unwrap();
        let input: super::CycloneDX = deser_jsonc::from_slice(input.as_bytes()).unwrap();
        assert!(super::merge(&mut output, input, &["app@".into()]).is_err());
    }
}
