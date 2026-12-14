use super::*;

fn chunk(tag: &[u8; 4], bytes: &[u8]) -> Vec<u8> {
    [tag.as_slice(), &(bytes.len() as u32).to_le_bytes(), bytes].concat()
}

// Original, minimal single-instrument SF2. Generated offline to avoid proprietary assets.
fn fixture() -> Vec<u8> {
    let info = chunk(
        b"LIST",
        &[
            b"INFO".to_vec(),
            chunk(b"ifil", &[2, 0, 1, 0]),
            chunk(b"isng", b"EMU8000\0"),
            chunk(b"INAM", b"Test\0\0"),
        ]
        .concat(),
    );
    let mut pcm = vec![0_u8; 512];
    for (i, frame) in pcm.chunks_exact_mut(2).take(192).enumerate() {
        frame.copy_from_slice(&(((i as f32 * 0.18).sin() * 12000.0) as i16).to_le_bytes());
    }
    let data = chunk(b"LIST", &[b"sdta".to_vec(), chunk(b"smpl", &pcm)].concat());
    let mut phdr = [0; 76];
    phdr[38 + 24] = 1;
    let mut inst = [0; 44];
    inst[22 + 20] = 1;
    let mut shdr = [0; 92];
    shdr[24] = 192;
    shdr[28] = 8;
    shdr[32] = 180;
    shdr[36..40].copy_from_slice(&44100u32.to_le_bytes());
    shdr[40] = 60;
    shdr[44] = 1;
    let bag = [0, 0, 0, 0, 1, 0, 0, 0];
    let params = chunk(
        b"LIST",
        &[
            b"pdta".to_vec(),
            chunk(b"phdr", &phdr),
            chunk(b"pbag", &bag),
            chunk(b"pmod", &[0; 10]),
            chunk(b"pgen", &[41, 0, 0, 0, 0, 0, 0, 0]),
            chunk(b"inst", &inst),
            chunk(b"ibag", &bag),
            chunk(b"imod", &[0; 10]),
            chunk(b"igen", &[53, 0, 0, 0, 0, 0, 0, 0]),
            chunk(b"shdr", &shdr),
        ]
        .concat(),
    );
    chunk(b"RIFF", &[b"sfbk".to_vec(), info, data, params].concat())
}

#[test]
fn prepared_swap_commits_once_and_retires_on_control_side() {
    let path = std::env::temp_dir().join(format!("ming-test-{}.sf2", std::process::id()));
    std::fs::write(&path, fixture()).unwrap();
    let font = prepare(Some(&path), 44_100).unwrap();
    std::fs::write(&path, b"invalid").unwrap();
    assert!(prepare(Some(&path), 44_100).is_err());
    std::fs::remove_file(path).unwrap();
    let (driver, mut render) = channels(44100, 0.5);
    let mut samples = [0.0; 512];
    std::thread::scope(|scope| {
        let install = scope.spawn(|| driver.replace(font, Duration::from_secs(3)));
        let deadline = Instant::now() + Duration::from_secs(3);
        while render.swaps.is_empty() {
            assert!(Instant::now() < deadline);
            std::thread::yield_now();
        }
        let start = Instant::now();
        render.process(&mut samples, 2);
        let elapsed = start.elapsed();
        install.join().unwrap().unwrap();
        assert!(render.synth.rustysynth.is_some());
        eprintln!("44100 Hz / 256 frames, prepared SF2 swap + render {elapsed:?}");
    });
    let status = Arc::new(AtomicU8::new(PENDING));
    assert!(driver
        .swaps
        .try_send(Swap {
            font: None,
            status: status.clone()
        })
        .is_ok());
    render.process(&mut samples, 2);
    assert_eq!(status.load(Ordering::Acquire), APPLIED);
    assert!(render.synth.rustysynth.is_none());
    assert!(driver.retired.try_recv().unwrap().font.is_some());
}

#[test]
fn disconnected_full_and_timed_out_control_queue_never_ack() {
    let (driver, mut render) = channels(44100, 0.5);
    assert!(driver.replace(None, Duration::ZERO).is_err());
    assert!(driver.replace(None, Duration::ZERO).is_err());
    render.process(&mut [0.0; 512], 2);
    assert_eq!(
        driver
            .retired
            .try_recv()
            .unwrap()
            .status
            .load(Ordering::Acquire),
        CANCELLED
    );
    drop(render);
    assert!(driver.replace(None, Duration::from_millis(10)).is_err());
}

#[test]
fn overflowed_note_off_flushes_stuck_notes_and_large_buffers_use_fixed_storage() {
    let (driver, mut render) = channels(44100, 0.5);
    driver.send(SynthCmd::NoteOn { midi: 60, vel: 60 });
    for _ in 1..CAPACITY {
        driver.send(SynthCmd::Sustain(true));
    }
    driver.send(SynthCmd::NoteOff { midi: 60 });
    assert!(driver.failed.load(Ordering::Acquire));
    let mut samples = vec![f32::NAN; 2 * (FRAMES * 3 + 17)];
    let ptr = render.synth.left_buf.as_ptr();
    render.process(&mut samples, 2);
    assert_eq!(render.synth.left_buf.as_ptr(), ptr);
    assert_eq!(render.synth.builtin.voice_count(), 0);
    assert!(samples.iter().all(|v| *v == 0.0));
}

#[test]
#[ignore = "offline synthetic SF2 benchmark; run explicitly with --ignored --nocapture"]
fn swap_timing() {
    let path = std::env::temp_dir().join(format!("ming-timing-{}.sf2", std::process::id()));
    std::fs::write(&path, fixture()).unwrap();
    let (driver, mut render) = channels(44100, 0.5);
    let mut output = [0.0; 512];
    let mut swaps = Vec::new();
    let mut loads = Vec::new();
    for _ in 0..11 {
        let start = Instant::now();
        let font = prepare(Some(&path), 44100).unwrap();
        loads.push(start.elapsed());
        let status = Arc::new(AtomicU8::new(PENDING));
        assert!(driver.swaps.try_send(Swap { font, status }).is_ok());
        let start = Instant::now();
        render.process(&mut output, 2);
        swaps.push(start.elapsed());
        drop(driver.retired.try_recv().unwrap());
    }
    std::fs::remove_file(path).unwrap();
    swaps.sort();
    loads.sort();
    eprintln!("Synthetic 44.1kHz/256 frames n=11: worker load min/median/max {:?}, swap+render min/median/max {:?}",[loads[0],loads[5],loads[10]],[swaps[0],swaps[5],swaps[10]]);
}
