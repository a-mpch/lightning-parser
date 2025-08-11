(function () {
  const el = document.getElementById("storm-terminal");
  if (!el) return;

  // Check if we're on a query path - if so, show static thunder
  const isQueryPage = window.location.pathname.startsWith('/q');
  if (isQueryPage) {
    // Load static thunder.txt for query pages
    fetch('/thunder.txt')
      .then(response => response.text())
      .then(data => {
        el.textContent = data;
        el.style.opacity = '0.08';
      })
      .catch(err => {
        console.warn('Failed to load thunder.txt:', err);
        el.textContent = ''; // Hide if can't load
      });
    return; // Exit early, no animation on query pages
  }

  // Frame files and storage
  const frames = {};
  const frameFiles = [
    "clouds_only_frame.txt",
    "clouds_only_frame_2.txt",
    "clouds_only_frame_3.txt",
    "thunder.txt",
    "clouds_only_frame_4.txt",
    "clouds_only_frame_5.txt",
    "clouds_only_frame_6.txt",
    "clouds_only_frame_7.txt",
    "clouds_only_frame_8.txt",
    "clouds_only_frame_9.txt",
  ];

  const animationSequence = [
    0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 8, 7, 6, 5, 4, 3, 2, 1, 0,
  ];

  let currentSequenceIndex = 0;
  let isPlaying = false;
  let frameLoadCount = 0;

  // Animation timing
  const frameInterval = 150; // ms between frames
  const pauseAfterComplete = 0; // pause after animation completes
  const pauseBeforeRestart = 150; // pause before restarting

  // Transition settings
  const transitionSpeed = 20; // ms per line during transition
  const pseudoCodeChars = "0123456789abcdefABCDEF{}[];()=<>!@#$%^&*+-/\\|~`";
  const transitionLines = 5; // number of lines to transition simultaneously

  // Normalize frames to same dimensions
  function normalizeFrames() {
    const maxLines = Math.max(
      ...Object.values(frames).map((f) => f.split("\n").length),
    );
    const maxWidth = Math.max(
      ...Object.values(frames).map((f) =>
        Math.max(...f.split("\n").map((line) => line.length)),
      ),
    );

    Object.keys(frames).forEach((key) => {
      const lines = frames[key].split("\n");
      while (lines.length < maxLines) {
        lines.push("");
      }
      frames[key] = lines.map((line) => line.padEnd(maxWidth, " ")).join("\n");
    });
  }

  // Generate pseudo-random code character
  function getRandomCodeChar() {
    return pseudoCodeChars[Math.floor(Math.random() * pseudoCodeChars.length)];
  }



  // Create intermediate frame with pseudo-code transition
  function createTransitionFrame(fromFrame, toFrame, progress, transitionLine) {
    const fromLines = fromFrame.split("\n");
    const toLines = toFrame.split("\n");
    const resultLines = [];

    for (let i = 0; i < fromLines.length; i++) {
      const fromLine = fromLines[i] || "";
      const toLine = toLines[i] || "";

      if (i < transitionLine - transitionLines || i > transitionLine) {
        // Lines not yet transitioning or already transitioned
        if (i <= transitionLine) {
          resultLines.push(toLine); // Already transitioned
        } else {
          resultLines.push(fromLine); // Not yet transitioning
        }
      } else {
        // Lines currently transitioning with pseudo-code
        let transitionedLine = "";
        for (let j = 0; j < Math.max(fromLine.length, toLine.length); j++) {
          const fromChar = fromLine[j] || " ";
          const toChar = toLine[j] || " ";

          if (fromChar === toChar) {
            transitionedLine += fromChar;
          } else if (fromChar === " " && toChar !== " ") {
            // Character appearing
            transitionedLine +=
              Math.random() < progress ? toChar : getRandomCodeChar();
          } else if (fromChar !== " " && toChar === " ") {
            // Character disappearing
            transitionedLine +=
              Math.random() < progress ? " " : getRandomCodeChar();
          } else {
            // Character changing
            transitionedLine +=
              Math.random() < progress ? toChar : getRandomCodeChar();
          }
        }
        resultLines.push(transitionedLine);
      }
    }

    return resultLines.join("\n");
  }

  // Animate transition between two frames
  function animateTransition(fromIndex, toIndex, callback) {
    const fromFrame = frames[fromIndex];
    const toFrame = frames[toIndex];

    if (!fromFrame || !toFrame) {
      callback();
      return;
    }

    const totalLines = fromFrame.split("\n").length;
    let currentLine = 0;
    const stepsPerLine = 4; // transition steps per line
    let stepInLine = 0;

    function transitionStep() {
      if (!isPlaying) return;

      const progress = stepInLine / stepsPerLine;
      const transitionFrame = createTransitionFrame(
        fromFrame,
        toFrame,
        progress,
        currentLine,
      );

      el.textContent = transitionFrame;

      stepInLine++;

      if (stepInLine >= stepsPerLine) {
        stepInLine = 0;
        currentLine += transitionLines;

        if (currentLine >= totalLines) {
          // Transition complete - show final frame
          el.textContent = toFrame;

          setTimeout(callback, frameInterval);
          return;
        }
      }

      setTimeout(transitionStep, transitionSpeed);
    }

    transitionStep();
  }

  // Main animation loop
  function renderFrame() {
    if (!isPlaying) return;

    const currentFrameIndex = animationSequence[currentSequenceIndex];
    const nextSequenceIndex = currentSequenceIndex + 1;

    if (nextSequenceIndex < animationSequence.length) {
      const nextFrameIndex = animationSequence[nextSequenceIndex];

      // Animate transition to next frame
      animateTransition(currentFrameIndex, nextFrameIndex, () => {
        currentSequenceIndex = nextSequenceIndex;
        renderFrame();
      });
    } else {
      // Animation sequence complete
      setTimeout(() => {
        currentSequenceIndex = 0;
        setTimeout(() => {
          if (isPlaying) {
            renderFrame();
          }
        }, pauseBeforeRestart);
      }, pauseAfterComplete);
    }
  }

  // Load all frame files
  function loadFrames() {
    frameFiles.forEach((filename, index) => {
      fetch(`/${filename}`)
        .then((response) => response.text())
        .then((data) => {
          frames[index] = data;
          frameLoadCount++;

          if (frameLoadCount === frameFiles.length) {
            normalizeFrames();
            startAnimation();
          }
        })
        .catch((err) => {
          console.warn(`Failed to load ${filename}:`, err);
          frameLoadCount++;

          if (frameLoadCount === frameFiles.length) {
            normalizeFrames();
            startAnimation();
          }
        });
    });
  }

  function startAnimation() {
    if (Object.keys(frames).length === 0) {
      console.warn("No frames loaded for thunder animation");
      // Fallback: show a test pattern
      el.textContent = "STORM ANIMATION LOADING...\n\n" + 
        "    ⚡  ☁️  ⚡  ☁️  ⚡\n" +
        "  ☁️    ⛈️    ☁️    ⛈️\n" +
        "    ⚡  ☁️  ⚡  ☁️  ⚡\n";
      return;
    }

    isPlaying = true;
    currentSequenceIndex = 0;

    // Show initial frame before starting transitions
    el.textContent = frames[animationSequence[0]];

    setTimeout(() => {
      if (isPlaying) {
        renderFrame();
      }
    }, frameInterval);
  }

  function stopAnimation() {
    isPlaying = false;
  }



  // Start loading frames when page is ready
  if (document.readyState === "loading") {
    document.addEventListener("DOMContentLoaded", loadFrames);
  } else {
    loadFrames();
  }

  // Pause animation when page is not visible
  document.addEventListener("visibilitychange", () => {
    if (document.hidden) {
      stopAnimation();
    } else {
      if (frameLoadCount === frameFiles.length) {
        startAnimation();
      }
    }
  });

  // Export for debugging
  window.thunderAnimation = {
    start: startAnimation,
    stop: stopAnimation,
    frames: frames,
    status: () => ({
      isPlaying,
      currentSequenceIndex,
      frameLoadCount,
      currentFrameIndex: animationSequence[currentSequenceIndex],
      animationSequence,
    }),
  };
})();
