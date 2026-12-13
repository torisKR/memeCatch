/** Paint at channel changes only. The screen is an emissive CRT texture. */
export function drawChannel(ctx: CanvasRenderingContext2D, channel: number) {
  const w = ctx.canvas.width, h = ctx.canvas.height;
  const color = ["#fff6d7", "#fff6d7", "#aeffe6", "#ffe68a", "#f7ecff", "#80ffe7", "#fffacf"][channel % 7];
  ctx.save();
  ctx.setTransform(w / 720, 0, 0, h / 510, 0, 0);
  const background = ctx.createRadialGradient(318, 275, 10, 360, 240, 415);
  background.addColorStop(0, "#333036");
  background.addColorStop(0.7, "#211f25");
  background.addColorStop(1, "#090910");
  ctx.fillStyle = background;
  ctx.fillRect(0, 0, 720, 510);

  const pixels = (rows: string[], x: number, y: number, size: number, flip = false) => {
    const start = x - rows[0].length * size / 2;
    rows.forEach((row, j) => {
      for (let i = 0; i < row.length; i++) {
        const dot = row[flip ? row.length - 1 - i : i];
        if (dot === " ") continue;
        ctx.fillStyle = dot === "+" ? "#ff7c6a" : dot === "*" ? "#ffcf39" : dot === "o" ? "#272731" : color;
        ctx.fillRect(Math.round(start + i * size), y + j * size, size + 0.3, size + 0.3);
      }
    });
  };
  const open = [" ### ", "#####", "#####", "#####", "#####", "#####", "#####", " ### "];
  const happy = ["  ##  ", " #### ", "##  ##", "#    #"];
  const wink = ["##    ", " ###  ", "   ###", " ###  ", "##    "];
  const heart = [" ++ ++ ", "+++++++", "+++++++", " +++++ ", "  +++  ", "   +   "];
  const star = ["   *   ", "  ***  ", "  ***  ", "*******", "  ***  ", "  ***  ", "   *   "];
  const smile = ["##           ##", " ##         ## ", "  ###########  ", "    #######    "];
  const laugh = ["#############", " ########### ", " ########### ", "  #########  ", "  ##+++++##  ", "   +++++++   ", "    +++++    "];
  const mode = channel % 7;
  ctx.shadowColor = color + "44";
  ctx.shadowBlur = 14;
  for (const side of [-1, 1]) {
    const x = 356 + side * 136;
    const eye = [open, happy, wink, star, heart, open, happy][mode];
    if (mode === 5 && side === 1) pixels(wink, x, 146, 17, true);
    else pixels(eye, x, 189 - eye.length * 8, 16, side > 0);
    pixels([" ++ ++ ++", "++ ++ ++ "], 357 + side * 191, 275, 11);
  }
  if (mode === 2 || mode === 1) pixels(laugh, 356, 264, 18);
  else if (mode === 5) pixels([" ##### ", "##   ##", "##   ##", "##   ##", " ##### "], 356, 268, 16);
  else pixels(smile, 356, 275, 16);
  ctx.shadowBlur = 0;
  for (const [x, y, k] of [[564, 75, 8], [135, 213, 5], [511, 357, 6]]) {
    pixels(["  *  ", "  *  ", "*****", "  *  ", "  *  "], x, y, k);
  }

  // Keep channel labels in the DOM so the same still works in low-data mode.
  ctx.font = "bold 26px ui-monospace, monospace";
  ctx.textAlign = "left";
  ctx.fillStyle = "#f1edda9e";
  ctx.fillText("MC", 58, 66);
  for (let bar = 0; bar < 3; bar++) ctx.fillRect(99 + bar * 8, 60 - bar * 5, 5, 6 + bar * 5);
  ctx.fillStyle = "rgba(0,0,0,0.115)";
  for (let y = 0; y < 510; y += 5) ctx.fillRect(0, y, 720, 1.5);
  const reflection = ctx.createLinearGradient(30, 0, 225, 485);
  reflection.addColorStop(0, "rgba(255,254,247,0.29)");
  reflection.addColorStop(0.25, "rgba(255,254,247,0.055)");
  reflection.addColorStop(0.5, "rgba(255,254,247,0)");
  ctx.fillStyle = reflection;
  ctx.fillRect(0, 0, 720, 510);
  ctx.restore();
}
