const { canvas_id: canvasId, characters: characterText } = await dioxus.recv();
const characters = Array.from(characterText);
const canvas = document.getElementById(canvasId);

let index = 0;
let writer;
let stroke = 0;
let generation = 0;
let ready = false;
let completed = false;
let failed = false;
let disposed = false;

function publish(progress, status) {
    dioxus.send({
        progress,
        status,
        ready,
        completed,
        failed,
        can_next: Boolean(window.HanziWriter) && index + 1 < characters.length,
    });
}

if (!canvas) {
    failed = true;
    publish('', 'Could not find the writing canvas.');
    dioxus.return();
}

function startQuiz() {
    if (!writer || disposed) return;
    stroke = 0;
    completed = false;
    ready = true;
    failed = false;
    publish(`Character ${index + 1} of ${characters.length}: ${characters[index]}`, 'Draw the first stroke.');
    writer.quiz({
        onCorrectStroke(data) {
            stroke = data.strokeNum + 1;
            publish(`Character ${index + 1} of ${characters.length}: ${characters[index]}`, 'Correct stroke! Keep going.');
        },
        onMistake() {
            publish(`Character ${index + 1} of ${characters.length}: ${characters[index]}`, 'Not quite; try that stroke again.');
        },
        onComplete(data) {
            completed = true;
            publish(
                `Character ${index + 1} of ${characters.length}: ${characters[index]}`,
                `Correct! Completed with ${data.totalMistakes} mistake(s).`,
            );
        },
    });
}

function loadCharacter() {
    if (disposed) return;
    const current = ++generation;
    if (writer) writer.cancelQuiz();
    writer = null;
    ready = false;
    failed = false;
    completed = false;
    canvas.replaceChildren();
    publish(`Character ${index + 1} of ${characters.length}: ${characters[index]}`, 'Loading character…');
    writer = window.HanziWriter.create(canvas, characters[index], {
        width: 250,
        height: 250,
        padding: 10,
        showCharacter: false,
        showOutline: true,
        radicalColor: '#168f16',
        onLoadCharDataSuccess() {
            queueMicrotask(() => {
                if (canvas.isConnected && current === generation && !disposed) startQuiz();
            });
        },
        onLoadCharDataError() {
            if (canvas.isConnected && current === generation && !disposed) {
                ready = false;
                failed = true;
                publish(
                    `Character ${index + 1} of ${characters.length}: ${characters[index]}`,
                    'Could not load stroke data for this character. Check your connection or try the next character.',
                );
            }
        },
    });
}

async function initialize() {
    if (!characters.length) {
        publish('', 'Enter characters and start practice.');
        return;
    }

    publish('', 'Loading Hanzi Writer…');
    try {
        if (!window.HanziWriter) {
            if (!window.hanziWriterLoading) {
                window.hanziWriterLoading = new Promise((resolve, reject) => {
                    const script = document.createElement('script');
                    script.src = 'https://cdn.jsdelivr.net/npm/hanzi-writer@3.7.3/dist/hanzi-writer.min.js';
                    script.onload = resolve;
                    script.onerror = () => {
                        script.remove();
                        reject(new Error('Script failed to load'));
                    };
                    document.head.appendChild(script);
                }).catch(error => {
                    window.hanziWriterLoading = null;
                    throw error;
                });
            }
            await window.hanziWriterLoading;
        }
        if (!disposed && canvas.isConnected) loadCharacter();
    } catch (_) {
        if (!disposed && canvas.isConnected) {
            ready = false;
            failed = true;
            publish('', 'Could not load Hanzi Writer. Check your connection and try again.');
        }
    }
}

async function playCharacter() {
    if (!ready || !writer) return;
    const current = generation;
    ready = false;
    writer.cancelQuiz();
    publish(`Character ${index + 1} of ${characters.length}: ${characters[index]}`, 'Playing the character. Practice will restart afterwards.');
    await writer.animateCharacter();
    if (canvas.isConnected && current === generation && !disposed) startQuiz();
}

function dispose() {
    disposed = true;
    generation++;
    if (writer) writer.cancelQuiz();
}

async function processActions() {
    while (!disposed) {
        const action = await dioxus.recv();
        if (action === 'dispose') {
            dispose();
            return;
        }
        if (action === 'hint' && ready && !completed) {
            writer.highlightStroke(stroke);
        } else if (action === 'play') {
            playCharacter();
        } else if (action === 'retry') {
            if (ready) startQuiz();
            else if (window.HanziWriter) loadCharacter();
            else initialize();
        } else if (action === 'next' && index + 1 < characters.length && window.HanziWriter) {
            index++;
            loadCharacter();
        }
    }
}

const actionTask = processActions();
await initialize();
await actionTask;