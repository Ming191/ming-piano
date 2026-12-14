use ming_piano_lib::adapters::audio::builtin_synth::BuiltinPianoSynth;

#[test]
fn builtin_synth_renders_audio_and_respects_sustain() {
    let mut synth = BuiltinPianoSynth::new(44100.0);
    synth.set_sustain(true);
    synth.note_on(60, 60);
    synth.note_off(60);
    assert_eq!(synth.voice_count(), 1);
    assert_eq!(synth.first_voice_state(), Some((true, false)));

    let mut left = vec![0.0_f32; 256];
    let mut right = vec![0.0_f32; 256];
    synth.render_stereo(&mut left, &mut right);
    assert!(left.iter().any(|&s| s.abs() > 0.001));

    synth.set_sustain(false);
    assert_eq!(synth.first_voice_state(), Some((false, true)));
}
