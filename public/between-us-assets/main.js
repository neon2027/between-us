'use strict';
const $ = (s) => document.querySelector(s),
    modal = $('dialog'),
    inside = $('#inside');
const questions = [
    'What’s one little thing I do that makes you feel loved?',
    'What part of your day would you love to spend together?',
    'Which memory of us still makes you laugh out loud?',
    'What’s one thing you wish I could see right now?',
    'Which song feels like our story, and why?',
    'What would our perfect lazy Sunday look like?',
    'What would you put in a tiny care package for me?',
    'What’s a moment with me you’d love to relive?',
    'When did you feel especially understood by me?',
    'What could we try together for the very first time?',
    'What should we name a café we run together?',
    'What’s one thing I could do on a hard day?',
    'What would we cook if we had a kitchen to ourselves?',
    'Which small win of yours should we celebrate?',
    'What’s something about us you hope never changes?',
    'If we had a whole day and no budget, what would we do?',
    'What tiny tradition should we start this month?',
    'What did you notice about me before I noticed you?',
    'Which ordinary sound would you like to wake up to together?',
    'What’s a little thing you’re looking forward to this week?',
    'What’s one thing you’d love to teach me?',
    'What would we pack for an imaginary trip tomorrow?',
    'Which photo of us would you put on a postcard?',
    'What’s one way we could make goodbyes a little easier?',
    'Which of my expressions do you know by heart?',
    'What would our younger selves find funny about us?',
    'What would help our next call feel more like a date?',
    'What would you like us to make more time for?',
    'What was the best part of your day that I missed?',
    'What’s something I said that stayed with you?',
];
const daily =
    (((Math.floor(Date.now() / 86400000) - Math.floor(Date.UTC(2026, 11, 18) / 86400000)) % questions.length) +
        questions.length) %
    questions.length;
let q = daily,
    saved = [],
    toastTimer;
const key = 'betweenus.picks.v1';
try {
    saved = [...new Set(JSON.parse(localStorage.getItem(key) || '[]'))].filter(
        (i) => Number.isInteger(i) && questions[i],
    );
} catch {}
function toast(s) {
    $('#toast').textContent = s;
    clearTimeout(toastTimer);
    toastTimer = setTimeout(() => ($('#toast').textContent = ''), 2600);
}
function showQuestion(i) {
    q = i;
    $('#question').textContent = questions[q];
    $('#label').textContent = q === daily ? 'Today’s question' : 'Conversation card';
    $('#favorite').setAttribute('aria-pressed', saved.includes(q));
    $('#favorite').title = saved.includes(q) ? 'Unsave question' : 'Save question';
    $('#count').textContent = saved.length || '';
}
function toggle(i) {
    const adding = !saved.includes(i);
    saved = adding ? [...saved, i] : saved.filter((n) => n !== i);
    try {
        localStorage.setItem(key, JSON.stringify(saved));
        toast(adding ? 'Question saved' : 'Question removed');
    } catch {
        toast('Changes last until you reload');
    }
    showQuestion(q);
}
function pick(length, old) {
    return (old + 1 + Math.floor(Math.random() * (length - 1))) % length;
}
$('#shuffleQ').onclick = () => showQuestion(pick(questions.length, q));
$('#favorite').onclick = () => toggle(q);
showQuestion(q);
function node(tag, body, cls, parent = inside) {
    const e = document.createElement(tag);
    e.className = cls || '';
    e.textContent = body;
    parent.append(e);
    return e;
}
function button(label, act, cls, parent) {
    const b = node('button', label, cls, parent);
    b.onclick = act;
    return b;
}
function step(category, title, hint) {
    inside.replaceChildren();
    node('div', category, 'label');
    const h = node('h2', title);
    h.id = 'title';
    h.tabIndex = -1;
    if (hint) node('p', hint);
    if (!modal.open) modal.showModal();
    modal.scrollTop = 0;
    h.focus({ preventScroll: true });
}
function buttons(...items) {
    const row = node('div', '', 'row');
    items.forEach(([label, act, cls]) => button(label, act, cls, row));
}
const closeDialog = () => modal.close();
$('#close').onclick = closeDialog;
modal.onclose = () => inside.replaceChildren();
modal.addEventListener('click', (e) => {
    if (e.target === modal) {
        const b = modal.getBoundingClientRect();
        if (e.clientX < b.left || e.clientX > b.right || e.clientY < b.top || e.clientY > b.bottom) closeDialog();
    }
});
function pair(a, b) {
    [a, b].forEach((s, i) => {
        const el = node('div', '', 'result');
        node('b', 'Partner ' + (i + 1), '', el);
        el.append(document.createTextNode(s));
    });
}
function library() {
    step(
        'Your collection',
        'Saved questions',
        saved.length
            ? 'Choose a card to bring it back to the sunset.'
            : 'Tap the heart on a question to save it in this browser.',
    );
    for (const i of saved) {
        const row = node('div', '', 'item');
        button(
            questions[i],
            () => {
                closeDialog();
                showQuestion(i);
                location.hash = 'home';
                $('#answer').focus();
            },
            'choice',
            row,
        );
        button(
            '×',
            () => {
                toggle(i);
                library();
            },
            'light',
            row,
        ).setAttribute('aria-label', 'Remove ' + questions[i]);
    }
    if (!saved.length)
        buttons([
            'Browse questions',
            () => {
                closeDialog();
                location.hash = 'home';
            },
        ]);
}
$('#saved').onclick = library;
function copyAction(label, value) {
    const b = button(
        label,
        async () => {
            try {
                await navigator.clipboard.writeText(value);
                b.textContent = 'Copied!';
            } catch {
                const t = node('textarea', '');
                t.readOnly = true;
                t.value = value;
                t.setAttribute('aria-label', 'Copy this text');
                t.select();
                b.disabled = true;
                b.textContent = 'Select and copy below';
            }
        },
        'light',
    );
    return b;
}
function chooseMode(title, local, call) {
    step(
        'Time for two',
        title,
        'Pass one device between you, or play aloud on a call. You can skip a turn or stop anytime.',
    );
    button('Share one device', local, 'choice');
    button('Play over a call', call, 'choice');
}
function pass(next) {
    step(
        'First answer hidden',
        'Pass it to your partner',
        'Your partner can take their turn now. Closing this window clears the answers.',
    );
    buttons(['I’m ready', next]);
}
function answer(first) {
    step(
        first ? 'Partner 2' : 'Partner 1',
        questions[q],
        first
            ? 'Write your answer before you see theirs.'
            : 'Your answer stays hidden while your partner takes a turn.',
    );
    const t = node('textarea', '');
    t.rows = 4;
    t.maxLength = 400;
    t.placeholder = 'Write a few words…';
    t.setAttribute('aria-label', 'Your answer');
    t.autocomplete = 'off';
    buttons(
        [
            first ? 'Reveal both' : 'Hide my answer',
            () => {
                const val = t.value.trim();
                if (!val) {
                    t.setCustomValidity('Write an answer or choose Skip.');
                    t.reportValidity();
                    return;
                }
                if (!first) return pass(() => answer(val));
                step('Your answers', questions[q]);
                pair(first, val);
                node('p', 'What detail would you like to hear more about?');
                buttons(['Done', closeDialog], ['Another card', another, 'light']);
            },
        ],
        ['Skip', another, 'light'],
    );
    t.oninput = () => t.setCustomValidity('');
}
function another() {
    showQuestion(pick(questions.length, q));
    questionMode();
}
function aloud() {
    step(
        'Over a call',
        questions[q],
        'Each write a private answer on your own device. Count down from three, then read them aloud or send them in your usual chat. No live sync is needed.',
    );
    copyAction('Copy question', questions[q]);
    buttons(
        [
            'Another card',
            () => {
                showQuestion(pick(questions.length, q));
                aloud();
            },
        ],
        ['Done', closeDialog, 'light'],
    );
}
function questionMode() {
    chooseMode('Answer together', () => answer(), aloud);
}
$('#answer').onclick = questionMode;
const moods = ['☀️  Happy', '🌤️  Calm', '🌧️  Low', '🌪️  Overwhelmed', '🌙  Sleepy', '🌈  Excited'];
function mood(first) {
    step(first ? 'Partner 2' : 'Partner 1', 'How are you feeling?', 'Pick what fits best right now.');
    moods.forEach((m) =>
        button(
            m,
            () => {
                if (!first) return pass(() => mood(m));
                step('Mood check-in', 'What would feel good?');
                pair(first, m);
                node(
                    'p',
                    'Take turns asking, “Would you like me to listen, help, distract you, or just keep you company?” Agree on one thing you both have energy for.',
                );
                buttons(['Finish', closeDialog], ['Check in again', () => mood(), 'light']);
            },
            'choice',
        ),
    );
}
function moodMode() {
    chooseMode(
        'Mood check-in',
        () => mood(),
        () => {
            step(
                'Over a call',
                'What’s your weather?',
                'Choose a word from the list in your head. Say your choices together on three, then each ask for one small thing you need.',
            );
            node('div', moods.join('\n'), 'result');
            buttons([
                'Give us a prompt',
                () => {
                    step(
                        'Take turns',
                        'What kind of company would help right now?',
                        'Try “I’d love a few minutes to vent” or “Could we do something silly?” Swap roles and check what you can each offer.',
                    );
                    buttons(['Done', closeDialog]);
                },
            ]);
        },
    );
}
$('#mood').onclick = moodMode;
const choices = [
    ['Sunrise', 'Sunset'],
    ['Cook together', 'Order takeout'],
    ['Road trip', 'Train ride'],
    ['A handwritten letter', 'A voice note'],
    ['Plan it all', 'Go with the flow'],
    ['Slow dance', 'Karaoke'],
    ['Seaside picnic', 'Mountain cabin'],
    ['Stay up late', 'Wake up early'],
    ['Super strength', 'Invisibility'],
    ['Comedy', 'Mystery'],
    ['Be the chef', 'Be the taste tester'],
    ['Coffee shop', 'Night market'],
    ['Sweet', 'Salty'],
    ['Paint portraits', 'Make a playlist'],
    ['A tiny house', 'A big garden'],
];
function game(call) {
    const start = Math.floor(Math.random() * choices.length);
    let i = 0,
        score = 0;
    function turn(first) {
        const [a, b] = choices[(start + i) % choices.length];
        step(
            'Round ' + (i + 1) + ' of 5',
            a + ' or ' + b + '?',
            call
                ? 'Read both options aloud. On three, say your picks, then mark the result.'
                : (first ? 'Partner 2' : 'Partner 1') + ', choose your favorite.',
        );
        if (call) buttons(['We matched', () => result(true)], ['Different picks', () => result(false), 'light']);
        else
            [a, b].forEach((v) =>
                button(v, () => (first ? result(first === v, first, v) : pass(() => turn(v))), 'choice'),
            );
    }
    function result(match, a, b) {
        if (match) score++;
        step('Round ' + (i + 1) + ' of 5', match ? 'It’s a match!' : 'Two different picks!');
        if (a) pair(a, b);
        node(
            'p',
            match ? 'What makes that choice special to each of you?' : 'What would make you try the other option?',
        );
        buttons([
            i < 4 ? 'Next round' : 'See results',
            () => {
                i++;
                if (i < 5) return turn();
                step(
                    'This or that',
                    score + ' of 5 matches',
                    'Every difference is a new story. Which answer surprised you most?',
                );
                buttons(['Play again', () => game(call)], ['Done', closeDialog, 'light']);
            },
        ]);
    }
    turn();
}
function gameMode() {
    chooseMode(
        'This or that',
        () => game(false),
        () => game(true),
    );
}
$('#game').onclick = gameMode;
const dates = [
    [
        '🎨',
        'Portrait swap',
        '10 min',
        'Draw each other without looking at your paper. Count to three, hold the drawings up and give them museum titles.',
    ],
    [
        '🎵',
        'Our tiny radio show',
        '15 min',
        'Each pick a song for the other. Introduce it like a radio host, play it on your own devices and explain the dedication.',
    ],
    [
        '🍿',
        'Movie in a minute',
        '10 min',
        'Pick three objects nearby. Use them as props for a one-minute movie. Your partner invents the sequel.',
    ],
    [
        '🌙',
        'The dream itinerary',
        '20 min',
        'Choose a place neither of you has visited. One plans the morning, the other plans the evening. Add one completely impossible stop.',
    ],
    [
        '☕',
        'Café for two',
        '15 min',
        'Bring a favorite drink. Give your imaginary café a name and pitch a signature snack inspired by each other.',
    ],
    [
        '📷',
        'Color scavenger hunt',
        '10 min',
        'Pick a color. Find three objects of that color and tell the story behind one. Keep private details off camera.',
    ],
    [
        '📝',
        'Story relay',
        '10 min',
        'Take turns adding one line. Begin with “The elevator opened onto a beach.” End with the two of you getting home before sunrise.',
    ],
    [
        '🎁',
        'The imaginary gift shop',
        '15 min',
        'Take turns finding things at home to pitch as pretend gifts. Award prizes for funniest, most useful and most unexpected.',
    ],
    [
        '🍜',
        'Kitchen challenge',
        '30 min',
        'Choose one ingredient you both have. Make different snacks with it, then describe them as if you were food critics.',
    ],
];
function spin(prev = -1) {
    const i = prev < 0 ? Math.floor(Math.random() * dates.length) : pick(dates.length, prev);
    const [emoji, name, time, instruction] = dates[i];
    step('Date roulette   ·   ' + time, name);
    node('span', emoji, 'big spinning');
    node('p', instruction);
    copyAction('Copy date idea', name + ' (' + time + ') — ' + instruction);
    buttons(['Spin again', () => spin(i)], ['Done', closeDialog, 'light']);
}
$('#date').onclick = () => spin();
$('#random').onclick = () => [gameMode, moodMode, spin][Math.floor(Math.random() * 3)]();
$('#privacy').onclick = () => {
    step(
        'Your privacy',
        'Just the two of you',
        'Only saved question numbers are kept in this browser. Anyone using the same browser profile can see them. Typed answers and choices stay in this window and clear when you close the activity.',
    );
    node(
        'p',
        'Playing over a call uses your own voice or chat app. Copying puts text on your clipboard. A downloaded workbook and any answers saved in it are yours to manage.',
    );
    buttons(
        ['Done', closeDialog],
        [
            'Clear saved cards',
            () => {
                step(
                    'Saved questions',
                    'Clear your collection?',
                    'This removes all saved questions from this browser.',
                );
                buttons(
                    [
                        'Clear all',
                        () => {
                            saved = [];
                            try {
                                localStorage.removeItem(key);
                            } catch {}
                            showQuestion(q);
                            closeDialog();
                            toast('Collection cleared');
                        },
                    ],
                    ['Cancel', closeDialog, 'light'],
                );
            },
            'light',
        ],
    );
};
function nav() {
    document.querySelectorAll('nav a').forEach((a) => a.classList.toggle('on', a.hash === (location.hash || '#home')));
}
addEventListener('hashchange', nav);
nav();
