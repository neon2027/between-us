const room = document.getElementById('call');

if (room) {
    const { code, kind, user, key, host, port, scheme } = room.dataset;
    const channel = `presence-calls.${code}`;
    const csrf = document.querySelector('meta[name="csrf-token"]').content;
    const el = (id) => document.getElementById(id);
    const buttons = { join: el('join'), mute: el('mute'), camera: el('camera'), hangup: el('hangup') };

    let socket = null;
    let peer = null;
    let partner = null;
    let local = null;
    let pending = [];
    let timer = null;
    let heartbeat = null;
    let meters = [];

    const status = (text) => (el('callStatus').textContent = text);

    buttons.join.onclick = async () => {
        buttons.join.disabled = true;
        try {
            local = await navigator.mediaDevices.getUserMedia({ audio: true, video: kind === 'video' });
        } catch {
            buttons.join.disabled = false;
            return status('Allow microphone' + (kind === 'video' ? ' and camera' : '') + ' access to join.');
        }
        el('localVideo').srcObject = local;
        watchLevel(local, el('localLevel'));
        buttons.mute.disabled = buttons.hangup.disabled = false;
        if (buttons.camera) buttons.camera.disabled = false;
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

    buttons.hangup.onclick = () => {
        leave();
        status('You left the call.');
    };

    addEventListener('pagehide', leave);

    function connect() {
        status('Connecting…');
        const protocol = scheme === 'https' ? 'wss' : 'ws';
        socket = new WebSocket(`${protocol}://${host}:${port}/app/${key}?protocol=7&client=js&version=8.4.0`);
        socket.onmessage = (message) => receive(JSON.parse(message.data));
        socket.onerror = () => status('Can’t reach the call server. Is `laravel reverb:start` running?');
    }

    async function receive({ event, data }) {
        const payload = typeof data === 'string' ? JSON.parse(data) : data;

        switch (event) {
            case 'pusher:connection_established':
                return subscribe(payload.socket_id);
            case 'pusher:ping':
                return send('pusher:pong', {});
            case 'pusher:error':
                return status(`Call server error: ${payload.message}`);
            case 'pusher_internal:subscription_succeeded':
                return arrived(payload.presence);
            case 'pusher_internal:member_added':
                partner = payload.user_id;
                el('remoteName').textContent = `${payload.user_info.name} joined`;
                return status('Your partner joined. Connecting…');
            case 'pusher_internal:member_removed':
                if (payload.user_id !== partner) return;
                closePeer();
                partner = null;
                el('remoteName').textContent = 'Waiting for your partner…';
                return status('Your partner left. Waiting for them to come back…');
            case 'client-signal':
                return signalled(payload);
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
            return status('Your package doesn’t include this call.');
        }
        send('pusher:subscribe', { channel, ...(await response.json()) });
    }

    async function arrived({ ids, hash }) {
        const others = ids.filter((id) => id !== user);
        if (others.length > 1) {
            leave();
            return status('This call already has two people in it.');
        }
        if (others.length === 0) return status('You’re in. Waiting for your partner to join…');

        partner = others[0];
        el('remoteName').textContent = hash[partner]?.name ?? 'Your partner';
        status('Connecting to your partner…');
        openPeer();
        await peer.setLocalDescription(await peer.createOffer());
        signal({ description: peer.localDescription });
    }

    async function signalled({ to, description, candidate }) {
        if (to !== user) return;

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
        } else if (candidate) {
            if (peer?.remoteDescription) await peer.addIceCandidate(candidate);
            else pending.push(candidate);
        }
    }

    function openPeer() {
        peer = new RTCPeerConnection({ iceServers: [] });
        local.getTracks().forEach((track) => peer.addTrack(track, local));
        peer.onicecandidate = ({ candidate }) => candidate && signal({ candidate });
        peer.ontrack = ({ streams: [stream] }) => {
            el('remoteVideo').srcObject = stream;
            watchLevel(stream, el('remoteLevel'));
        };
        peer.onconnectionstatechange = () => {
            if (peer?.connectionState === 'connected') {
                status(`Connected. Enjoy your ${kind} call!`);
                startTimer();
            } else if (peer?.connectionState === 'failed') {
                status('The connection failed. Try hanging up and joining again.');
            }
        };
    }

    function closePeer() {
        peer?.close();
        peer = null;
        pending = [];
        el('remoteVideo').srcObject = null;
        stopTimer();
    }

    function leave() {
        closePeer();
        if (socket?.readyState === WebSocket.OPEN) send('pusher:unsubscribe', { channel });
        socket?.close();
        socket = null;
        local?.getTracks().forEach((track) => track.stop());
        local = null;
        meters.forEach((context) => context.close());
        meters = [];
        buttons.join.disabled = false;
        buttons.mute.disabled = buttons.hangup.disabled = true;
        if (buttons.camera) buttons.camera.disabled = true;
    }

    function signal(message) {
        send('client-signal', { to: partner, ...JSON.parse(JSON.stringify(message)) }, channel);
    }

    function send(event, data, on) {
        socket.send(JSON.stringify(on ? { event, data, channel: on } : { event, data }));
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
        if (!stream.getAudioTracks().length) return;
        const context = new AudioContext();
        const analyser = context.createAnalyser();
        const samples = new Uint8Array(analyser.fftSize);
        context.createMediaStreamSource(stream).connect(analyser);
        meters.push(context);
        const tick = () => {
            if (context.state === 'closed') return (meter.value = 0);
            analyser.getByteTimeDomainData(samples);
            const peak = samples.reduce((max, sample) => Math.max(max, Math.abs(sample - 128)), 0);
            meter.value = Math.min(1, peak / 64);
            requestAnimationFrame(tick);
        };
        tick();
    }
}
