/// <reference path="./volley.js" />
// The combat samples are embedded alongside the engine so file:// stays
// playable. Other cues are synthesized on the same clock and volume bus.
declare const GUNFIRE: { rifle: string; cannon: string };
type Cue =
  | "lift"
  | "deal"
  | "cancel"
  | "land"
  | "deploy"
  | "cast"
  | "coin"
  | "pay"
  | "order"
  | "commit"
  | "strike"
  | "turn"
  | "win"
  | "loss";

function createSounds() {
  const audio = createBattleAudio(() =>
    [GUNFIRE.rifle, GUNFIRE.cannon].map(
      (sample) => Uint8Array.from(atob(sample), (c) => c.charCodeAt(0)).buffer,
    ),
  );
  let noise: AudioBuffer;

  function play(cue: Cue, after = 0) {
    if (!audio.output) return;
    const { ctx, bus } = audio.output;
    if (ctx.state === "closed") return;
    if (!noise) {
      noise = ctx.createBuffer(
        1,
        Math.ceil(ctx.sampleRate * 0.6),
        ctx.sampleRate,
      );
      const data = noise.getChannelData(0);
      for (let j = 0; j < data.length; j++) data[j] = Math.random() * 2 - 1;
    }
    const start = ctx.currentTime + after;
    function envelope(
      node: AudioScheduledSourceNode,
      out: AudioNode,
      time: number,
      duration: number,
      level: number,
      attack: number,
    ) {
      const gain = ctx.createGain();
      const at = start + time;
      gain.gain.setValueAtTime(0, at);
      gain.gain.linearRampToValueAtTime(level, at + attack);
      gain.gain.exponentialRampToValueAtTime(0.0001, at + duration);
      out.connect(gain).connect(bus);
      node.start(at);
      node.stop(at + duration + 0.005);
    }
    function tone(
      hz: number,
      level: number,
      duration: number,
      time = 0,
      end = hz,
    ) {
      const osc = ctx.createOscillator();
      osc.frequency.setValueAtTime(hz, start + time);
      osc.frequency.exponentialRampToValueAtTime(
        end,
        start + time + duration * 0.65,
      );
      envelope(osc, osc, time, duration, level, 0.006);
    }
    function brush(hz: number, level: number, duration: number, time = 0) {
      const src = ctx.createBufferSource(),
        band = ctx.createBiquadFilter();
      src.buffer = noise;
      band.type = "bandpass";
      band.Q.value = 0.7;
      band.frequency.setValueAtTime(hz, start + time);
      band.frequency.exponentialRampToValueAtTime(
        hz * 0.4,
        start + time + duration,
      );
      envelope(src, src.connect(band), time, duration, level, duration * 0.17);
    }
    function bell(hz: number, time: number) {
      tone(hz, 0.13, 0.57, time);
      tone(hz * 2.02, 0.042, 0.27, time);
      tone(hz * 3.1, 0.017, 0.15, time);
    }
    switch (cue) {
      case "lift":
        brush(3700, 0.13, 0.13);
        break;
      case "cancel":
        brush(1600, 0.1, 0.13);
        break;
      case "deal":
        for (let i = 0; i < 4; i++)
          brush(2200 + i * 500, 0.12, 0.12, i * 0.055);
        break;
      case "land":
        brush(780, 0.23, 0.19);
        tone(164, 0.34, 0.23, 0, 77);
        tone(345, 0.06, 0.11);
        break;
      case "deploy":
        brush(1800, 0.21, 0.12);
        tone(250, 0.29, 0.16, 0, 107);
        tone(115, 0.15, 0.22, 0.025, 80);
        break;
      case "order":
        tone(410, 0.11, 0.08, 0, 330);
        brush(1950, 0.07, 0.085);
        break;
      case "coin":
        bell(1046, 0);
        bell(1318, 0.068);
        break;
      case "pay":
        brush(2700, 0.09, 0.076);
        tone(1245, 0.068, 0.12, 0, 980);
        tone(880, 0.053, 0.14, 0.046, 785);
        break;
      case "cast":
        brush(2100, 0.16, 0.32);
        bell(523, 0.06);
        break;
      case "turn":
        bell(392, 0);
        bell(523, 0.085);
        break;
      case "commit":
        brush(870, 0.24, 0.16);
        tone(188, 0.3, 0.21, 0, 73);
        [392, 494, 659].forEach((n, i) => bell(n, 0.09 + i * 0.09));
        break;
      case "strike":
        brush(850, 0.24, 0.15);
        brush(3200, 0.23, 0.18, 0.07);
        tone(165, 0.45, 0.34, 0.067, 46);
        tone(890, 0.09, 0.19, 0.08, 708);
        break;
      case "win":
        [392, 523, 659, 784].forEach((n, i) => bell(n, i * 0.12));
        tone(196, 0.14, 1.1);
        break;
      case "loss":
        tone(196, 0.18, 0.79, 0, 165);
        tone(131, 0.23, 1, 0.16, 98);
        brush(350, 0.15, 0.47);
        break;
    }
  }
  return {
    get enabled() {
      return audio.enabled;
    },
    toggle() {
      audio.toggle();
      if (audio.enabled) play("order");
    },
    play,
    fire: audio.fire,
  };
}
