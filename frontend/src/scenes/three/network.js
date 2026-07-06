// Wrapper fininho de WebSocket pra cena da quadra.
// Mensagens são objetos JS serializados como JSON.

export class CourtSocket {
    constructor(url) {
        this.url = url;
        this.ws = null;
        this.onMessage = () => {};
        this.onOpen = () => {};
        this.onClose = () => {};
    }

    connect() {
        this.ws = new WebSocket(this.url);
        this.ws.addEventListener('open', () => this.onOpen());
        this.ws.addEventListener('close', () => this.onClose());
        this.ws.addEventListener('error', (e) => console.error('[ws] error', e));
        this.ws.addEventListener('message', (e) => {
            try {
                this.onMessage(JSON.parse(e.data));
            } catch (err) {
                console.warn('[ws] parse fail', err, e.data);
            }
        });
    }

    send(msg) {
        if (this.ws && this.ws.readyState === WebSocket.OPEN) {
            this.ws.send(JSON.stringify(msg));
        }
    }

    close() {
        if (this.ws) this.ws.close();
    }
}

export function makeUrl() {
    const proto = location.protocol === 'https:' ? 'wss:' : 'ws:';
    return `${proto}//${location.host}/ws/court`;
}
