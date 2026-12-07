export function subscribe<Listener>(listeners: Set<Listener>, listener: Listener): () => void {
    listeners.add(listener);

    return () => listeners.delete(listener);
}

export function notify(listeners: ReadonlySet<() => void>): void {
    for (const listener of listeners) {
        listener();
    }
}
