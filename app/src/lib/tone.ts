// A short double beep made by the browser itself: no sound file, and the
// audio device is given back as soon as it has sounded.
let sounding = false;

export function warningTone(): void {
  if (sounding || typeof AudioContext === "undefined") return;
  sounding = true;
  let audio: AudioContext;
  try {
    audio = new AudioContext();
  } catch {
    sounding = false; // no audio device
    return;
  }
  const done = () => {
    if (!sounding) return;
    sounding = false;
    void audio.close().catch(() => undefined);
  };
  const start = audio.currentTime + 0.02;
  const gain = audio.createGain();
  gain.gain.value = 0;
  gain.connect(audio.destination);
  const osc = audio.createOscillator();
  osc.frequency.value = 880;
  osc.connect(gain);
  for (const at of [start, start + 0.22]) {
    // Ramps instead of steps, so it does not click.
    gain.gain.setValueAtTime(0, at);
    gain.gain.linearRampToValueAtTime(0.25, at + 0.01);
    gain.gain.setValueAtTime(0.25, at + 0.13);
    gain.gain.linearRampToValueAtTime(0, at + 0.15);
  }
  osc.onended = done;
  osc.start(start);
  osc.stop(start + 0.4);
  // Without a device the clock may stand still and "ended" never comes.
  setTimeout(done, 1500);
}
