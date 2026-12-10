let raindrops, r2, speeds, s2;
let size = 10; // Default font size
let w, h;
let bars = [];
let barChars = [];
let input = [];
let bgMusic;
let type, hit;
let playMode = false;
let charDelay = 3000;
let charRate = 1;
let drops = [];
let score = 0;
let pows;
let minDelay = 200,
  maxSpeed = 1.3;
let gRD = 10,
  gRS = 0.001;
let explosions = [];
let vel = 0.1;
let delay = 1000;
let introStrings = [
  "Alimad Intercative Entertainment Presents",
  "The Madrix",
  "Type play and press enter to begin",
];
let t = 0.0;
let introRainDrops = [];
let charProg = [];
let outputs = [];
let layer = 0;
let done1 = false,
  done2 = false,
  done3 = false;
let outputProg = [];
let lastCommand;
let allCharacters =
  "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-=!@#$%^&*()_+[];',./{}:<>?`~";
let playModeCharacters =
  "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-=.,/";
let range = allCharacters.split("");
let playChars = playModeCharacters.split("");
let lC;
let digitalFont;
let bgColor;
let bgOpacity = 20;
let speed = 1;
let textColor;
let cursorBlinkInterval = 500;
let cursorTimer = cursorBlinkInterval;
let cursorVisible = true;
let cursorPos = 0;
let assetsFolder = "";
function preload() {
  digitalFont = loadFont(assetsFolder + "fonts/console.ttf");
}

function setup() {
  createCanvas(windowWidth, windowHeight, P2D);
  initialize(size);
  noStroke();
  bgMusic = loadSound(assetsFolder + "sound/music.mp3", onLoadedMusic);
  type = [
    loadSound(assetsFolder + "sound/type.mp3"),
    loadSound(assetsFolder + "sound/type.mp3"),
    loadSound(assetsFolder + "sound/type.mp3"),
  ];
  hit = [
    loadSound(assetsFolder + "sound/hit.mp3"),
    loadSound(assetsFolder + "sound/hit.mp3"),
    loadSound(assetsFolder + "sound/hit.mp3"),
  ];
  noSmooth();
  bgColor = color(0, 0, 0);
  textColor = color(0, 255, 0);
  background(0);
}
function onLoadedMusic() {
  bgMusic.play();
  bgMusic.setVolume(0.01);
  bgMusic.loop();
  for (let i = 0; i < hit.length; i++) {
    hit[i].setVolume(0.008);
    type[i].setVolume(0.008);
  }
}
function initialize(newSize) {
  size = newSize;
  textSize(size);
  textFont(digitalFont);
  updateWindowSize();
  updateArrays();
}

function updateWindowSize() {
  w = floor(width / size);
  h = floor(height / size);
}

function updateArrays() {
  raindrops = new Array(w).fill(0).map(() => random(0, -h - 1));
  r2 = new Array(w).fill(0).map(() => random(0, -h - 1));
  speeds = new Array(w).fill(0).map(() => random(0.5, 1));
  s2 = new Array(w).fill(0).map(() => random(0.5, 1));
  introRainDrops = new Array(w).fill(0).map(() => 0);
  pows = new Array(w).fill(255);
}

function draw() {
  t += deltaTime;
  textSize(size);
  fill(bgColor.levels[0], bgColor.levels[1], bgColor.levels[2], bgOpacity);
  rect(-4, -4, width + 4, height + 4);

  if (layer == 0) {
    if (t < 5000) {
      let introText = introStrings[0].split("");
      for (let i = 0; i < introRainDrops.length; i++) {
        fill(0, 255, 0, 150);
        introRainDrops[i] += 0.25;
        let xPos = width / 2 - (introText.length * size) / 2 + i * size;
        text(
          introText[i],
          xPos,
          constrain(introRainDrops[i] + raindrops[i] / 10, 0, h / 2) * size
        );
      }
    } else if (t < 10000) {
      if (!done1) {
        for (let i = 0; i < introRainDrops.length; i++) {
          introRainDrops[i] = 0;
        }
        done1 = true;
      }
      let introText = introStrings[1].split("");
      for (let i = 0; i < introRainDrops.length; i++) {
        fill(0, 255, 0, 150);
        introRainDrops[i] += 0.25;
        let xPos = width / 2 - (introText.length * size) / 2 + i * size;
        text(
          introText[i],
          xPos,
          constrain(introRainDrops[i] + raindrops[i] / 10, 0, h / 2) * size
        );
      }
    } else if (t < 15000) {
      if (!done2) {
        for (let i = 0; i < introRainDrops.length; i++) {
          introRainDrops[i] = 0;
        }
        done2 = true;
      }
      let introText = introStrings[2].split("");
      for (let i = 0; i < introRainDrops.length; i++) {
        fill(0, 255, 0, 150);
        introRainDrops[i] += 0.25;
        let xPos = width / 2 - (introText.length * size) / 2 + i * size;
        text(
          introText[i],
          xPos,
          constrain(introRainDrops[i] + raindrops[i] / 10, 0, h / 2) * size
        );
      }
    } else {
      layer = 2;
    }
  } else if (layer == 2) {
    if (!playMode) {
      drawTypedCharacters();
      drawCursor();
    } else {
      drawFallingPlay();
      if (charDelay <= 0) {
        addFalling();
      } else {
        charDelay -= deltaTime;
      }
    }
    drawFallingCharacters();
    drawCommandOutputs();
  }
}

function drawFallingPlay() {
  for (let i = drops.length - 1; i >= 0; i--) {
    drops[i]?.update();
    drops[i]?.display();
    if (drops[i]?.y > height) {
      drops[i].destroy();
    }
  }
  fill(textColor);
  text("Score: " + score, 0, h * size + 2);

  for (let i = explosions.length - 1; i >= 0; i--) {
    explosions[i].update();
    explosions[i].display();
  }
  for (let i = 0; i < w; i++) {
    fill(textColor.levels[0],textColor.levels[1],textColor.levels[2], constrain(pows[i], 0, 255));
    rect(i * size, (h - 1) * size, size, size / 5);
  }
}
function addFalling() {
  let x = int(random(w));
  let ch = playChars[int(random(playChars.length))];
  let yvel = vel * random(0.6, 1);
  let c = textColor;
  if(random(1) > 0.98){
    c = color(9, 255, 255);
  }
  drops.push(new Drop(x, 0, ch, yvel, c));
  
  charDelay = delay;
  if (vel < maxSpeed) {
    vel += gRS;
  }
  if (delay > minDelay) {
    delay -= gRD;
  }
}
function drawTypedCharacters() {
  fill(textColor.levels[0], textColor.levels[1], textColor.levels[2], 100);
  for (let i = 0; i < charProg.length; i++) {
    for (let j = 0; j < constrain(charProg[i], 0, h + 1); j++) {
      text(input[i], i * size, j * size);
    }
    if (charProg[i] <= 2 + h) {
      for (let j = i; j < w; j++) {
        text(input[i], j * size, charProg[i] * size);
      }
    }
    charProg[i]++;
  }
}

function drawCursor() {
  if (millis() - cursorTimer >= cursorBlinkInterval) {
    cursorVisible = !cursorVisible;
    cursorTimer = millis();
  }
  if (cursorVisible && cursorPos >= 0 && cursorPos <= input.length) {
    fill(textColor);
    rect(cursorPos * size, size, size, size / 5); // Adjust cursor height
  }
}

function drawFallingCharacters() {
  for (let j = 0; j < bars.length; j++) {
    bars[j] += speed;
    if (bars[j] > h + 2) {
      bars.splice(j, 1);
      barChars.splice(j, 1);
    }
  }
  fill(textColor);
  for (let i = 0; i < w; i++) {
    if (input.length <= i) {
      raindrops[i] += speeds[i] * speed;
      r2[i] += s2[i] * speed;
      if (raindrops[i] > h + 2) {
        raindrops[i] = 0;
        if (playMode) {
          raindrops[i] = -10000000;
        }
      }
      if (r2[i] > h + 2) {
        r2[i] = 0;
        if (playMode) {
          r2[i] = -10000000;
        }
      }
      for (let j = 0; j < bars.length; j++) {
        text(barChars[j], i * size, (bars[j] + int(raindrops[i] / 20)) * size);
      }
      text(
        range[int(random(0, range.length))],
        i * size,
        int(raindrops[i]) * size
      );
      text(range[int(random(0, range.length))], i * size, int(r2[i]) * size);
    }
  }
}

function drawCommandOutputs() {
  textSize(size);
  for (let i = 0; i < outputProg.length; i++) {
    if (outputProg[i] < h + 3) {
      if (outputs[i] == "Type the falling characters.") {
        outputProg[i] += 0.1;
      } else {
        outputProg[i] += 0.5;
      }
      let xPos = width / 2 - (outputs[i].length * size) / 2;
      let yPos = int(outputProg[i]) * size;
      fill(bgColor.levels[0], bgColor.levels[1], bgColor.levels[2], 100);
      rect(xPos, yPos, size * outputs[i].length, size);
      fill(textColor);
      text(outputs[i], xPos, int(yPos));
    }
    if (outputs[i] === "Exiting Application." && outputProg[i] > h) {
      noLoop();
    }
  }
}

function keyPressed() {
  if (playMode) {
    for (let i = 0; i < drops.length; i++) {
      if (drops[i].ch.toLowerCase() == str(key).toLowerCase()) {
        let expl = new Explosion(
          drops[i].x * size,
          drops[i].y * size,
          constrain(constrain(drops[i].speed * size * 5, 0, size), 0, size + 2),
          20,
          drops[i].col
        );
        for (let i = 0; i < type.length; i++) {
          if (!type[i].isPlaying()) {
            type[i].play();
            break;
          }
        }
        explosions.push(expl);
        drops[i].destroy();
        i--;
      }
    }
  } else {
    if (keyCode === BACKSPACE) {
      if (input.length > 0 && cursorPos > 0) {
        input.splice(cursorPos - 1, 1);
        charProg.splice(cursorPos - 1, 1);
        cursorPos--;
      }
    } else if (keyCode === DELETE) {
      if (cursorPos < input.length) {
        input.splice(cursorPos, 1);
        charProg.splice(cursorPos, 1);
      }
    } else if (keyCode === LEFT_ARROW) {
      if (cursorPos > 0) {
        cursorPos--;
      }
    } else if (keyCode === RIGHT_ARROW) {
      if (cursorPos < input.length) {
        cursorPos++;
      }
    } else if (keyCode === UP_ARROW) {
      if (lastCommand) {
        input = Array.from(lastCommand);
        charProg = Array(lastCommand.length).fill(0);
        cursorPos = lastCommand.length;
      }
    } else if (
      keyCode !== ENTER &&
      keyCode !== SHIFT &&
      keyCode !== CONTROL &&
      keyCode !== ALT &&
      keyCode !== TAB
    ) {
      if (isAlphanumericOrSymbol(key)) {
        lC = key;
        input.splice(cursorPos, 0, key);
        charProg.splice(cursorPos, 0, 0);
        cursorPos++;
      }
    } else if (keyCode === ENTER) {
      processCommand();
    }
  }
}

function processCommand() {
  let inp = input.join("");
  if (input.length > 0) {
    lastCommand = inp;
  }
  if (inp) {
    let { command, parameter } = parseInput(inp);
    let output = "";

    switch (command) {
      case "exit":
        output = "Exiting Application.";
        break;
      case "play":
        output = "Type the falling characters.";
        score = 0;
        playMode = true;
        explosions.splice(0);
        drops.splice(0);
        pows.fill(255);
        break;
      case "score":
        output = "Last score: " + score;
        break;
      case "size":
        try {
          let newSize = int(parameter.trim());
          if (newSize > 0) {
            initialize(newSize);
            output = "Font size and arrays re-initialized to: " + newSize;
          } else {
            output = "Size must be greater than 0.";
          }
        } catch (e) {
          output = "Invalid size format. Please enter a valid number.";
        }
        break;
      case "fps":
        try {
          let fps = float(parameter.trim());
          if (fps > 0) {
            frameRate(fps);
            output = "Framerate set to: " + fps;
          } else {
            output = "Framerate must be greater than 0.";
          }
        } catch (e) {
          output = "Invalid fps format. Please enter a valid number.";
        }
        break;
      case "maxspeed":
        try {
          let val = float(parameter.trim());
          if (val > 0) {
            maxSpeed = val;
            output = "Max Speed set to: " + val;
          } else {
            output = "Max Speed must be greater than 0.";
          }
        } catch (e) {
          output = "Invalid fps format. Please enter a valid number.";
        }
        break;
      case "mindelay":
        try {
          let val = float(parameter.trim());
          if (val > 0) {
            minDelay = val;
            output = "Minumium Delay: " + val;
          } else {
            output = "Minumum delay must be greater than 0.";
          }
        } catch (e) {
          output = "Invalid fps format. Please enter a valid number.";
        }
        break;
      case "difficulty":
        try {
          let val = float(parameter.trim());
          if (val > 0) {
            minDelay = val;
            output = "Difficulty: " + val;
            gRS = 0.0003 * val;
            gRD = 10 * val;
          } else {
            output = "Difficulty must be greater than 0.";
          }
        } catch (e) {
          output = "Invalid fps format. Please enter a valid number.";
        }
        break;
      case "speed":
        try {
          let spd = float(parameter.trim());
          speed = spd;
          output = "Speed set to: " + spd;
        } catch (e) {
          output = "Invalid speed format. Please enter a valid number.";
        }
        break;
      case "setarr":
        if (parameter) {
          range = parameter.split("");
          output = "Character array changed to: " + parameter;
        } else {
          output = "No parameter provided for " + command + ".";
        }
        break;
      case "playchars":
        if (parameter) {
          playChars = parameter.split("");
          output = "Character array changed to: " + parameter;
        } else {
          output = "No parameter provided for " + command + ".";
        }
        break;
      case "reset":
        range = allCharacters.split("");
        playChars = playModeCharacters.split("");
        output = "Character array reset.";
        break;
      case "splice":
        spliceScreen();
        output = "spliceed Screen";
        break;
      case "setcolor":
        output = setColor(parameter);
        break;
      case "setbgcolor":
        output = setBackgroundColor(parameter);
        break;
      case "setfade":
        output = setFade(parameter);
        break;
      case "setfont":
        setFont(parameter);
        break;
      default:
        output = "Unknown command: " + command;
        break;
    }

    outputs.push(output);
    outputProg.push(0);

    // Reset state
    barChars.splice(0);
    bars.splice(0);
    input.splice(0);
    charProg.splice(0);
    cursorPos = 0;
  }
}

function spliceScreen() {
  for (let i = 0; i < r2.length; i++) {
    r2[i] = -50;
    raindrops[i] = -80;
  }
}

function setColor(parameter) {
  let rgb = parameter.split(",");
  if (rgb.length == 3) {
    try {
      let r = parseInt(rgb[0].trim());
      let g = parseInt(rgb[1].trim());
      let b = parseInt(rgb[2].trim());
      textColor = color(r, g, b);
      return "Text color changed to: (" + r + ", " + g + ", " + b + ")";
    } catch (e) {
      return "Invalid color format. Use 'setcolor R, G, B'.";
    }
  } else {
    return "Invalid color format. Use 'setcolor R, G, B'.";
  }
}

function setBackgroundColor(parameter) {
  let bgRgb = parameter.split(",");
  if (bgRgb.length == 3) {
    try {
      let bgR = parseInt(bgRgb[0].trim());
      let bgG = parseInt(bgRgb[1].trim());
      let bgB = parseInt(bgRgb[2].trim());
      bgColor = color(bgR, bgG, bgB);
      return (
        "Background color changed to: (" + bgR + ", " + bgG + ", " + bgB + ")"
      );
    } catch (e) {
      return "Invalid color format. Use 'setbgcolor R, G, B'.";
    }
  } else {
    return "Invalid color format. Use 'setbgcolor R, G, B'.";
  }
}

function setFade(parameter) {
  try {
    let opacity = parseInt(parameter.trim());
    if (opacity >= 0 && opacity <= 255) {
      bgOpacity = opacity;
      return "Background opacity changed to: " + opacity;
    } else {
      return "Opacity value must be between 0 and 255.";
    }
  } catch (e) {
    return "Invalid opacity value. Use 'setfade opacity'.";
  }
}
function setFont(fontName) {
  let fontPath = assetsFolder + "fonts/" + fontName + ".ttf"; // Adjust extension as needed

  try {
    // Try to load the font
    digitalFont = loadFont(fontPath);
    textSize(size);
    textFont(digitalFont);
    outputs.push("Font changed to: " + fontName);
  } catch (e) {
    // Handle the case where the font is not found
    outputs.push("Font not found: " + fontName);
  }

  outputProg.push(0);
}

function parseInput(input) {
  input = input.trim().toLowerCase();
  let parts = splitTokens(input, " ");

  if (parts.length >= 2) {
    let command = parts[0];
    let parameter = join(subset(parts, 1), " ");
    return { command, parameter };
  } else if (parts.length == 1) {
    return { command: parts[0], parameter: "" };
  } else {
    return { command: "", parameter: "" };
  }
}

function isAlphanumericOrSymbol(key) {
  if (
    (key >= "A" && key <= "Z") ||
    (key >= "a" && key <= "z") ||
    (key >= "0" && key <= "9") ||
    "~!@#$%^&*()-=_+[]\\{}|;':\",./<>? ".indexOf(key) != -1
  ) {
    return true;
  }
  return false;
}
class Drop {
  constructor(_x, _y, _ch, _speed, _color) {
    this.x = _x;
    this.y = _y;
    this.ch = _ch;
    this.speed = _speed;
    this.col = _color;
  }

  update() {
    this.y += this.speed;
  }

  display() {
    fill(this.col);
    text(this.ch, int(this.x) * size, int(this.y) * size);

    if (this.y >= h) {
      if (pows[this.x] <= 0) {
      } else {
        explosions.push(
          new Explosion(
            this.x * size,
            this.y * size,
            size / 1.2,
            20,
            color(255, 0, 0)
          )
        );
        for (var i = 0; i < w; i++) {
          pows[i] -= (255 / abs(this.x - i + 0.001)) * 2;
        }
        this.destroy();
      }
      if (this.y > h + 5) {
        lose();
      }
    }
  }
  destroy() {
    let index = drops.indexOf(this);
    if(this.col != textColor){
      for(let i = 0; i < w; i++){
        pows[i] = 255;
        
      }
    }
    //print(this.col);
    if (index > -1) {
      drops.splice(index, 1);
    }
  }
}
function lose() {
  playMode = false;
  for (let i = 0; i < raindrops.length; i++) {
    raindrops[i] = 0;
    r2[i] = 0;
  }
  explosions.splice(0);
  drops.splice(0);
  delay = 1000;
  vel = 0.1;
}
class Explosion {
  constructor(_x, _y, _radius, _particles, _color) {
    this.x = _x;
    this.y = _y;
    this.radius = _radius;
    this.t = 1;
    this.ptcles = [];
    this.fillcolor = _color;
    for (let i = 0; i < _particles; i++) {
      this.ptcles.push(createVector(_x, _y));
    }
    if (_color != textColor) {
      for (let i = 0; i < hit.length; i++) {
        if (!hit[i].isPlaying()) {
          hit[i].play();
          break;
        }
      }
    }
  }

  update() {
    this.t += deltaTime;
    for (let i = 0; i < this.ptcles.length; i++) {
      let rt = this.t / 1000;
      let speed = 1 / rt;
      speed /= 10;
      let rad = (i / this.ptcles.length) * PI * 2;
      this.ptcles[i].add(p5.Vector.fromAngle(rad).mult(random(1, 5) * speed));
    }
  }

  display() {
    if (this.fillcolor == textColor) {
      score += int(this.radius);
    }
    fill(this.fillcolor);
    for (let i = 0; i < this.ptcles.length; i++) {
      textSize(this.radius * random(0.8, 1.2));
      let xpos = int((this.ptcles[i].x - this.radius / 2) / size) * size;
      let ypos = int((this.ptcles[i].y - this.radius / 2) / size) * size;
      text(
        allCharacters[
          int(
            constrain(
              int(xpos + ypos) % allCharacters.length,
              0,
              allCharacters.length
            )
          )
        ],
        xpos,
        ypos
      );
    }
    if (this.t > 1000) {
      this.finito();
    }
  }

  finito() {
    let index = explosions.indexOf(this);
    if (index > -1) {
      explosions.splice(index, 1);
    }
  }
}
