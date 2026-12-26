//! A tiny macOS host for the locally built NIH-plug Safety Limiter VST3 only.
//! Run as a root NIH-plug example after cargo xtask bundle safety_limiter --release --locked.
//! The synthetic samples stay in memory. No device, audio files, installation or UI.
#[cfg(not(target_os = "macos"))]
compile_error!("This example uses a macOS CFBundle");

use core_foundation::{base::TCFType, bundle::CFBundle, string::CFString, url::CFURL};
use std::{env, ffi::c_void, mem, path::PathBuf, process::ExitCode, ptr};
use vst3_sys::base::{kResultOk, IPluginBase, IPluginFactory, PClassInfo};
use vst3_sys::vst::{
    AudioBusBuffers, BusDirections, IAudioProcessor, IComponent, MediaTypes, ProcessData,
    ProcessModes, ProcessSetup, SymbolicSampleSizes,
};
use vst3_sys::{ComInterface, VstPtr};

const N: usize = 64;
const FLOAT: i32 = SymbolicSampleSizes::kSample32 as i32;

fn measure(processor: &VstPtr<dyn IAudioProcessor>, mode: i32, impulse: f32) -> (usize, f32) {
    let mut input = [[0.0_f32; N]; 2];
    input[0][0] = impulse;
    input[1][0] = impulse;
    let original = input;
    let mut output = [[f32::NAN; N]; 2];
    let mut src = input.each_mut().map(|ch| ch.as_mut_ptr().cast());
    let mut dst = output.each_mut().map(|ch| ch.as_mut_ptr().cast());
    let bus = |buffers| AudioBusBuffers {
        num_channels: 2,
        silence_flags: 0,
        buffers,
    };
    let mut inputs = bus(src.as_mut_ptr());
    let mut outputs = bus(dst.as_mut_ptr());
    // SAFETY: The remaining fields are nullable pointers to optional events, parameter
    // queues and transport data. No such information is available in this host.
    let mut data = ProcessData {
        process_mode: mode,
        symbolic_sample_size: FLOAT,
        num_samples: N as i32,
        num_inputs: 1,
        num_outputs: 1,
        inputs: &mut inputs,
        outputs: &mut outputs,
        ..unsafe { mem::zeroed() }
    };
    // SAFETY: Distinct stereo buffers and channel pointer arrays live through process().
    assert_eq!(unsafe { processor.process(&mut data) }, kResultOk);
    let mut changed = 0;
    let mut peak = 0.0_f32;
    for (out, expected) in output.iter().flatten().zip(original.iter().flatten()) {
        assert!(out.is_finite(), "invalid or unwritten sample");
        changed += usize::from(out != expected);
        peak = peak.max(out.abs());
    }
    (changed, peak)
}

fn check(factory: VstPtr<dyn IPluginFactory>) -> bool {
    let mut raw = ptr::null_mut();
    // SAFETY: This host targets the single-component Safety Limiter bundle at the pinned
    // revision. The class-info fields are integers and byte arrays. Each returned interface
    // transfers one reference, released before bundleExit. This wrapper ignores host context.
    let component = unsafe {
        assert_eq!(factory.count_classes(), 1);
        let mut info: PClassInfo = mem::zeroed();
        assert_eq!(factory.get_class_info(0, &mut info), kResultOk);
        assert_eq!(info.cid.data, *b"SafetyLimtrRvdH.");
        assert_eq!(
            factory.create_instance(&info.cid, &<dyn IComponent>::IID, &mut raw),
            kResultOk
        );
        let component = VstPtr::<dyn IComponent>::owned(raw.cast()).expect("IComponent");
        assert_eq!(component.initialize(ptr::null_mut()), kResultOk);
        for direction in [BusDirections::kInput, BusDirections::kOutput] {
            assert_eq!(
                component.activate_bus(MediaTypes::kAudio as i32, direction as i32, 0, 1),
                kResultOk
            );
        }
        component
    };
    let processor = component
        .cast::<dyn IAudioProcessor>()
        .expect("IAudioProcessor");
    use ProcessModes::*;
    let mut passed = true;
    println!("Mode       Quiet changes    Hot changes    Hot peak    Result");
    for (mode, name) in [
        (kRealtime, "Realtime"),
        (kOffline, "Offline"),
        (kOffline, "Offline"),
        (kRealtime, "Realtime"),
        (kRealtime, "Realtime"),
        (kPrefetch, "Prefetch"),
    ] {
        let mode = mode as i32;
        let setup = ProcessSetup {
            process_mode: mode,
            symbolic_sample_size: FLOAT,
            max_samples_per_block: N as i32,
            sample_rate: 48000.0,
        };
        // SAFETY: The instance is inactive on entry to each setup. Both blocks match it.
        unsafe {
            assert_eq!(processor.setup_processing(&setup), kResultOk);
            assert_eq!(component.set_active(1), kResultOk);
            assert_eq!(processor.set_processing(1), kResultOk);
        }
        let (quiet, _) = measure(&processor, mode, 0.25);
        let (hot, peak) = measure(&processor, mode, 1.5);
        // SAFETY: Both process calls have returned. Keep the component for the next setup.
        unsafe {
            assert_eq!(processor.set_processing(0), kResultOk);
            assert_eq!(component.set_active(0), kResultOk);
        }
        let ok = quiet == 0
            && if mode == kOffline as i32 {
                hot == 0
            } else {
                hot > 0 && peak > 0.0 && peak <= 1.0
            };
        passed &= ok;
        let result = if ok { "ok" } else { "MISMATCH" };
        println!("{name:<10} {quiet:>13} {hot:>14} {peak:>11.6}    {result}");
    }
    // SAFETY: The component is inactive, and no host callbacks or stream are pending.
    assert_eq!(unsafe { component.terminate() }, kResultOk);
    passed
}

fn main() -> ExitCode {
    let target = env::var_os("CARGO_TARGET_DIR").unwrap_or_else(|| "target".into());
    let file = PathBuf::from(target).join("bundled/Safety Limiter.vst3");
    let url = CFURL::from_path(
        file.canonicalize().expect("Build Safety Limiter first"),
        true,
    )
    .unwrap();
    let bundle = CFBundle::new(url).expect("CFBundle");
    let symbol = |name| {
        let p = bundle.function_pointer_for_name(CFString::new(name));
        assert!(!p.is_null(), "missing {name}");
        p
    };
    // SAFETY: Use only the trusted local build. These signatures match nih_export_vst3!.
    // The bundle outlives the factory, the component and all calls through those pointers.
    let passed = unsafe {
        let enter: extern "C" fn(*mut c_void) -> bool = mem::transmute(symbol("bundleEntry"));
        let factory: extern "system" fn() -> *mut c_void =
            mem::transmute(symbol("GetPluginFactory"));
        let exit: extern "C" fn() -> bool = mem::transmute(symbol("bundleExit"));
        assert!(enter(bundle.as_concrete_TypeRef() as *mut c_void));
        let result = check(VstPtr::owned(factory().cast()).expect("IPluginFactory"));
        assert!(exit());
        result
    };
    if passed {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}
