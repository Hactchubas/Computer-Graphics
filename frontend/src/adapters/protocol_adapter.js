/**
 * Adapter de protocolo — normaliza mensagens do WebSocket.
 * Se o formato wire mudar, só este arquivo precisa ser atualizado.
 */

export function parseFrame(message) {
    if (message.type !== 'frame') return null;
    return message;
}

export function buildRequest(action, params = {}) {
    return { action, params };
}
