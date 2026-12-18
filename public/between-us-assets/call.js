const room = document.getElementById('call');

if (room) {
    const { code, kind, user, key, host, port, scheme } = room.dataset;
    const channel = `presence-calls.${code}`;
    const csrf = document.querySelector('meta[name="csrf-token"]').content;
    const el = (id) => document.getElementById(id);
    const buttons = {
        join: el('join'),
        mute: el('mute'),
        camera: el('camera'),
        hangup: el('hangup'),
        listen: el('listen'),
    };
    const remote = el('remoteVideo');

    // Reverb and Pusher reject client messages over 10 KB, and iPhone offers often exceed that...
    const CHUNK_SIZE = 4000;

    let joined = false;
    let socket = null;
    let retries = 0;
    let peer = null;
    let partner = null;
    let local = null;
    let pending = [];
    let iceServers = [];
    let outgoingCandidates = [];
    let candidateFlush = null;
    let incoming = new Map();
    let timer = null;
    let heartbeat = null;
    let audio = null;

    const status = (text) => (el('callStatus').textContent = text);
    const connected = () => peer?.connectionState === 'connected';

    buttons.join.onclick = async () => {
        buttons.join.disabled = true;
        audio = new AudioContext();
        try {
            local = await navigator.mediaDevices.getUserMedia({
                audio: { echoCancellation: true, noiseSuppression: true },
                video:
                    kind === 'video'
                        ? {
                              facingMode: 'user',
                              width: { ideal: 640 },
                              height: { ideal: 480 },
                              frameRate: { ideal: 24 },
                          }
                        : false,
            });
        } catch {
            buttons.join.disabled = false;
            return status('Allow microphone' + (kind === 'video' ? ' and camera' : '') + ' access to join.');
        }
        try {
            iceServers = await loadIceServers();
        } catch {
            stopLocal();
            buttons.join.disabled = false;
            return status('Couldn’t prepare the call. Check your connection and try again.');
        }
        el('localVideo').srcObject = local;
        watchLevel(local, el('localLevel'));
        buttons.mute.disabled = buttons.hangup.disabled = false;
        if (buttons.camera) buttons.camera.disabled = false;
        joined = true;
        connect();
    };

    buttons.mute.onclick = () => {
        const track = local.getAudioTracks()[0];
        track.enabled = !track.enabled;
        buttons.mute.textContent = track.enabled ? 'Mute' : 'Unmute';
    };

    if (buttons.camera) {
        buttons.camera.onclick = () => {
            const track = local.getVideoTracks()[0];
            track.enabled = !track.enabled;
            buttons.camera.textContent = track.enabled ? 'Camera off' : 'Camera on';
        };
    }

    buttons.listen.onclick = () => {
        audio?.resume();
        remote.play().then(() => (buttons.listen.hidden = true));
    };

    buttons.hangup.onclick = () => {
        hangUp();
        status('You left the call.');
    };

    addEventListener('pagehide', hangUp);

    function hangUp() {
        signal({ bye: true });
        leave();
    }

    function connect() {
        if (!joined) return;
        if (!connected()) status('Connecting…');
        const protocol = scheme === 'https' ? 'wss' : 'ws';
        socket = new WebSocket(`${protocol}://${host}:${port}/app/${key}?protocol=7&client=js&version=8.4.0`);
        socket.onmessage = (message) => receive(JSON.parse(message.data));
        socket.onclose = reconnect;
    }

    // Phones drop the socket when the screen locks or another app opens, so rejoin quietly...
    function reconnect() {
        socket = null;
        if (!joined) return;
        if (!connected()) status('Reconnecting to the call server…');
        const delay = Math.min(10_000, 1000 * 2 ** retries++);
        setTimeout(connect, delay);
    }

    async function receive({ event, data }) {
        const payload = typeof data === 'string' ? JSON.parse(data) : data;

        switch (event) {
            case 'pusher:connection_established':
                retries = 0;
                return subscribe(payload.socket_id);
            case 'pusher:ping':
                return send('pusher:pong', {});
            case 'pusher:error':
                return payload.code >= 4000 && payload.code < 4100
                    ? status(`Call server refused the connection: ${payload.message}`)
                    : null;
            case 'pusher_internal:subscription_succeeded':
                return arrived(payload.presence);
            case 'pusher_internal:member_added':
                partner = payload.user_id;
                el('remoteName').textContent = payload.user_info.name;
                return connected() ? null : status('Your partner joined. Connecting…');
            case 'pusher_internal:member_removed':
                if (payload.user_id !== partner || connected()) return;
                closePeer();
                partner = null;
                el('remoteName').textContent = 'Waiting for your partner…';
                return status('Your partner left. Waiting for them to come back…');
            case 'client-signal':
                return received(payload);
        }
    }

    async function subscribe(socketId) {
        const response = await fetch('/broadcasting/auth', {
            method: 'POST',
            headers: { 'X-CSRF-TOKEN': csrf, Accept: 'application/json' },
            body: new URLSearchParams({ socket_id: socketId, channel_name: channel }),
        });
        if (!response.ok) {
            leave();
            return status('Your package doesn’t include this call, or its minutes are used up.');
        }
        send('pusher:subscribe', { channel, ...(await response.json()) });
    }

    async function arrived({ ids, hash }) {
        const others = ids.filter((id) => id !== user);
        if (others.length > 1) {
            leave();
            return status('This call already has two people in it.');
        }
        if (others.length === 0) {
            return connected() ? null : status('You’re in. Waiting for your partner to join…');
        }

        partner = others[0];
        el('remoteName').textContent = hash[partner]?.name ?? 'Your partner';
        if (connected()) return;
        status('Connecting to your partner…');
        await offer();
    }

    async function offer() {
        closePeer();
        openPeer();
        await peer.setLocalDescription(await peer.createOffer());
        signal({ description: peer.localDescription });
    }

    function received({ to, id, part, parts, chunk }) {
        if (to !== user) return;
        const pieces = incoming.get(id) ?? [];
        pieces[part] = chunk;
        incoming.set(id, pieces);
        if (pieces.filter((piece) => piece !== undefined).length < parts) return;
        incoming.delete(id);
        signalled(JSON.parse(pieces.join('')));
    }

    async function signalled({ description, candidates, bye }) {
        if (bye) {
            closePeer();
            el('remoteName').textContent = 'Waiting for your partner…';
            return status('Your partner hung up. Waiting for them to come back…');
        }
        if (description) {
            const collided = description.type === 'offer' && peer?.signalingState === 'have-local-offer';
            if (collided && Number(user) > Number(partner)) return;
            if (description.type === 'answer' && peer?.signalingState !== 'have-local-offer') return;
            if (description.type === 'offer') {
                closePeer();
                openPeer();
            }
            await peer.setRemoteDescription(description);
            for (const queued of pending.splice(0)) await peer.addIceCandidate(queued);
            if (description.type === 'offer') {
                await peer.setLocalDescription(await peer.createAnswer());
                signal({ description: peer.localDescription });
            }
        }
        for (const candidate of candidates ?? []) {
            if (peer?.remoteDescription) await peer.addIceCandidate(candidate).catch(() => {});
            else pending.push(candidate);
        }
    }

    function openPeer() {
        peer = new RTCPeerConnection({ iceServers });
        local.getTracks().forEach((track) => peer.addTrack(track, local));
        peer.onicecandidate = ({ candidate }) => candidate && queueCandidate(candidate);
        peer.ontrack = ({ streams: [stream] }) => {
            if (remote.srcObject === stream) return;
            remote.srcObject = stream;
            remote.play().catch(() => (buttons.listen.hidden = false));
            watchLevel(stream, el('remoteLevel'));
        };
        peer.onconnectionstatechange = () => {
            const state = peer?.connectionState;
            if (state === 'connected') {
                status(`Connected. Enjoy your ${kind} call!`);
                if (!timer) startTimer();
            } else if (state === 'disconnected') {
                status('The connection dropped. Trying to reconnect…');
            } else if (state === 'failed') {
                stopTimer();
                status('The connection failed. Trying again…');
                if (partner && Number(user) < Number(partner)) offer();
            }
        };
    }

    async function loadIceServers() {
        const response = await fetch(`/calls/${code}/ice-servers`, {
            method: 'POST',
            headers: { 'X-CSRF-TOKEN': csrf, Accept: 'application/json' },
        });
        if (!response.ok) throw new Error(`ICE servers: ${response.status}`);
        return (await response.json()).iceServers;
    }

    function closePeer() {
        peer?.close();
        peer = null;
        pending = [];
        outgoingCandidates = [];
        remote.srcObject = null;
        buttons.listen.hidden = true;
        stopTimer();
    }

    function leave() {
        joined = false;
        closePeer();
        if (socket?.readyState === WebSocket.OPEN) send('pusher:unsubscribe', { channel });
        socket?.close();
        socket = null;
        stopLocal();
        audio?.close();
        audio = null;
        buttons.join.disabled = false;
        buttons.mute.disabled = buttons.hangup.disabled = true;
        if (buttons.camera) buttons.camera.disabled = true;
    }

    function stopLocal() {
        local?.getTracks().forEach((track) => track.stop());
        local = null;
    }

    function queueCandidate(candidate) {
        outgoingCandidates.push(candidate.toJSON());
        clearTimeout(candidateFlush);
        candidateFlush = setTimeout(() => {
            const candidates = outgoingCandidates.splice(0);
            if (candidates.length) signal({ candidates });
        }, 250);
    }

    function signal(message) {
        if (socket?.readyState !== WebSocket.OPEN || !partner) return;
        const text = JSON.stringify(message);
        const id = `${user}-${Date.now()}-${Math.random().toString(36).slice(2, 8)}`;
        const parts = Math.ceil(text.length / CHUNK_SIZE);
        for (let part = 0; part < parts; part++) {
            const chunk = text.slice(part * CHUNK_SIZE, (part + 1) * CHUNK_SIZE);
            send('client-signal', { to: partner, id, part, parts, chunk }, channel);
        }
    }

    function send(event, data, on) {
        socket?.send(JSON.stringify(on ? { event, data, channel: on } : { event, data }));
    }

    function startTimer() {
        stopTimer();
        const started = Date.now();
        timer = setInterval(() => {
            const seconds = Math.floor((Date.now() - started) / 1000);
            el('elapsed').textContent = `${Math.floor(seconds / 60)}:${String(seconds % 60).padStart(2, '0')}`;
        }, 1000);
        countMinute();
        heartbeat = setInterval(countMinute, 60_000);
    }

    function stopTimer() {
        clearInterval(timer);
        clearInterval(heartbeat);
        timer = heartbeat = null;
        el('elapsed').textContent = '0:00';
    }

    async function countMinute() {
        const response = await fetch(`/calls/${code}/minutes`, {
            method: 'POST',
            headers: { 'X-CSRF-TOKEN': csrf, Accept: 'application/json' },
        });
        if (!response.ok) return;
        const { counted, used, allowance, remaining } = await response.json();
        el('used').textContent = used;
        if (!counted && remaining === 0) {
            leave();
            status(`You’ve used all ${allowance} ${kind} minutes in your package this month.`);
        }
    }

    function watchLevel(stream, meter) {
        if (!audio || !stream.getAudioTracks().length) return;
        const analyser = audio.createAnalyser();
        const samples = new Uint8Array(analyser.fftSize);
        audio.createMediaStreamSource(stream).connect(analyser);
        const tick = () => {
            if (!audio || audio.state === 'closed') return (meter.value = 0);
            analyser.getByteTimeDomainData(samples);
            const peak = samples.reduce((max, sample) => Math.max(max, Math.abs(sample - 128)), 0);
            meter.value = Math.min(1, peak / 64);
            requestAnimationFrame(tick);
        };
        tick();
    }
}
