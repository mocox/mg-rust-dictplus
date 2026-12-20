const paramObj = await dioxus.recv();
let id = paramObj.id;
let characters = paramObj.characters;

console.log('[writing-practice] received characters:', { paramObj });

const root = document.getElementById(id);
if (!root) dioxus.return();

console.log('[writing-practice] root found:', { root });

root.replaceChildren();
if (!characters.length) {
    root.textContent = 'Enter characters and start practice.';
    console.log('[writing-practice] no characters were passed to the practice script');
    dioxus.return();
}

console.log('[writing-practice] received characters:', { characters });

root.replaceChildren();
if (!characters.length) {
    console.warn('[writing-practice] no characters were passed to the practice script');
    root.textContent = 'No characters were passed to the practice area. Check the browser console for [writing-practice] diagnostics.';
    dioxus.return();
}

const progress = document.createElement('p');
const status = document.createElement('p');
status.setAttribute('role', 'status');
status.setAttribute('aria-live', 'polite');
const canvas = document.createElement('div');
canvas.style.cssText = 'width:250px;height:250px;border:1px solid #888;margin:1em auto;touch-action:none';
const controls = document.createElement('div');
controls.style.cssText = 'display:flex;justify-content:center;gap:0.5em;flex-wrap:wrap';
function button(label, action) {
    const element = document.createElement('button');
    element.textContent = label;
    element.style.cssText = 'border:1px solid #888;border-radius:4px;padding:0.5em';
    element.addEventListener('click', action);
    controls.appendChild(element);
    return element;
}
root.append(progress, status, canvas, controls);

let index = 0;
let writer;
let stroke = 0;
let generation = 0;
let ready = false;
let completed = false;
const hint = button('Stroke hint', () => {
    if (ready && !completed) writer.highlightStroke(stroke);
});
const play = button('Play character', async () => {
    if (!ready) return;
    const current = generation;
    ready = false;
    updateControls();
    writer.cancelQuiz();
    status.textContent = 'Playing the character. Practice will restart afterwards.';
    await writer.animateCharacter();
    if (!root.isConnected || current !== generation) return;
    startQuiz();
});
const retry = button('Try again', () => {
    if (ready) startQuiz();
    else if (window.HanziWriter) loadCharacter();
    else initialize();
});
const next = button('Next character', () => {
    if (index + 1 < characters.length) {
        index++;
        loadCharacter();
    }
});
function updateControls() {
    hint.disabled = !ready || completed;
    play.disabled = !ready;
    retry.disabled = !ready && !root.dataset.failed;
    next.disabled = !window.HanziWriter || index + 1 >= characters.length;
}
function startQuiz() {
    if (!writer) return;
    stroke = 0;
    completed = false;
    ready = true;
    status.textContent = 'Draw the first stroke.';
    updateControls();
    writer.quiz({
        onCorrectStroke(data) {
            stroke = data.strokeNum + 1;
            status.textContent = 'Correct stroke! Keep going.';
        },
        onMistake() { status.textContent = 'Not quite; try that stroke again.'; },
        onComplete(data) {
            completed = true;
            status.textContent = `Correct! Completed with ${data.totalMistakes} mistake(s).`;
            updateControls();
        },
    });
}
function loadCharacter() {
    const current = ++generation;
    if (writer) writer.cancelQuiz();
    writer = null;
    ready = false;
    delete root.dataset.failed;
    completed = false;
    canvas.replaceChildren();
    progress.textContent = `Character ${index + 1} of ${characters.length}: ${characters[index]}`;
    status.textContent = 'Loading character…';
    updateControls();
    writer = HanziWriter.create(canvas, characters[index], {
        width: 250, height: 250, padding: 10,
        showCharacter: false, showOutline: true, radicalColor: '#168f16',
        onLoadCharDataSuccess() {
            queueMicrotask(() => {
                if (root.isConnected && current === generation) startQuiz();
            });
        },
        onLoadCharDataError() {
            if (root.isConnected && current === generation) {
                status.textContent = 'Could not load stroke data for this character. Check your connection or try the next character.';
                root.dataset.failed = 'true';
                updateControls();
            }
        },
    });
}
async function initialize() {
  delete root.dataset.failed;
  updateControls();
  status.textContent = 'Loading Hanzi Writer…';
  try {
    if (!window.HanziWriter) {
        if (!window.hanziWriterLoading) {
            window.hanziWriterLoading = new Promise((resolve, reject) => {
                const script = document.createElement('script');
                script.src = 'https://cdn.jsdelivr.net/npm/hanzi-writer@3.7.3/dist/hanzi-writer.min.js';
                script.onload = resolve;
                script.onerror = () => { script.remove(); reject(new Error('Script failed to load')); };
                document.head.appendChild(script);
            }).catch(error => { window.hanziWriterLoading = null; throw error; });
        }
        await window.hanziWriterLoading;
    }
    if (root.isConnected) loadCharacter();
  } catch (_) {
    if (root.isConnected) {
        status.textContent = 'Could not load Hanzi Writer. Check your connection and try again.';
        root.dataset.failed = 'true';
        updateControls();
    }
  }
}
initialize();