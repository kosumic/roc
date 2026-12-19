// @ts-check
// Both the duel and the standalone puzzles embed this mixer and the same two
// recordings. A browser may refuse storage or audio without blocking play.
/** @param {() => ArrayBuffer[]} samples */
function createBattleAudio(samples) {
  let enabled = true;
  try {
    enabled = localStorage.getItem("roc-audio") !== "false";
  } catch {}
  const volume = 0.46;
  function connect() {
    const ctx = new AudioContext();
    const bus = ctx.createGain();
    bus.gain.value = volume;
    bus.connect(ctx.destination);
    const shots = Promise.all(
      samples().map((a) => ctx.decodeAudioData(a)),
    ).catch(() => null);
    return { ctx, bus, shots };
  }
  /** @type {ReturnType<typeof connect> | undefined} */
  let output;
  function unlock() {
    if (!enabled || !window.AudioContext) return;
    try {
      output ??= connect();
      if (output.ctx.state === "suspended")
        void output.ctx.resume().catch(() => {});
    } catch {}
  }
  // Touch browsers may grant audio playback only on release. A keyboard or
  // assistive click can also be the first interaction on a saved duel.
  for (const gesture of ["pointerdown", "pointerup", "keydown", "click"])
    document.addEventListener(gesture, unlock, { capture: true });
  // Schedule once per damage step. Stagger the cracks and bound the mix even if
  // a dozen troops charge or a single attacker hits several blockers.
  /** @param {number} infantry @param {boolean} artillery @param {number} [after] */
  async function fire(infantry, artillery, after = 0) {
    if (!enabled || !output || (!infantry && !artillery)) return;
    const { ctx, bus, shots } = output;
    const at = ctx.currentTime + 0.045 + after;
    const buffers = await shots;
    if (!enabled || ctx.state === "closed" || !buffers) return;
    const start = Math.max(at, ctx.currentTime);
    const count = Math.min(infantry, artillery ? 2 : 3);
    const level = 0.74 / Math.sqrt(count + Number(artillery));
    /** @param {AudioBuffer} buffer @param {number} offset @param {number} scale */
    function shot(buffer, offset, scale) {
      const src = ctx.createBufferSource();
      const gain = ctx.createGain();
      src.buffer = buffer;
      src.playbackRate.value = 0.96 + Math.random() * 0.08;
      gain.gain.value = level * scale;
      src.connect(gain).connect(bus);
      src.start(start + offset);
    }
    for (let i = 0; i < count; i++) shot(buffers[0], [0, 0.067, 0.155][i], 1);
    if (artillery) shot(buffers[1], count ? 0.116 : 0, 0.86);
  }
  return {
    get enabled() {
      return enabled;
    },
    get output() {
      return enabled ? output : undefined;
    },
    toggle() {
      enabled = !enabled;
      try {
        localStorage.setItem("roc-audio", String(enabled));
      } catch {}
      unlock();
      output?.bus.gain.setTargetAtTime(
        enabled ? volume : 0,
        output.ctx.currentTime,
        0.008,
      );
    },
    fire,
  };
}
