pub enum State {
    Connected,
    AwaitingHandshake,
    Ready,
    AwaitingResponse,
    Closed,
}
