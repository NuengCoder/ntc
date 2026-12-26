import BackButton from './BackButton'

interface Props {
  onBack(): void
}

export default function HelpScreen({ onBack }: Props) {
  return (
    <div className="screen help-screen">
      <div className="topbar">
        <BackButton onClick={onBack} label="Menu" />
      </div>
      <header className="game-head">
        <h1>
          Help <span className="grad">XO</span>
        </h1>
        <p className="muted">Rules, modes, online seats and sound cues.</p>
      </header>

      <div className="help-grid">
        <section className="panel help-card">
          <h2>Modes</h2>
          <h3>Simple XO</h3>
          <p>Fixed 3×3 grid. Players take turns placing O and X; 3 in a row (horizontal, vertical or diagonal) wins. Full board with no line is a draw.</p>
          <h3>Complex XO</h3>
          <p>Starts as a 5×5 grid. Placing a mark on an outer border cell grows the grid outward on that side (a corner grows both sides). First to 5 in a row wins in local 2-player play.</p>
          <h3>SComplex XO</h3>
          <p>Same rules as Complex XO, but the board is seeded with obstacles: planets (moon-style cells with 3–5 colored layers) and black holes. Both are obstacles — you cannot place O/X/W/Z on them, and they break any line passing through them. Obstacles are seeded per game so online players see the same board, and newly grown edge cells roll the same seeded rule.</p>
        </section>

        <section className="panel help-card">
          <h2>Online XO</h2>
          <p>Rooms hold 2–4 players. Marks are assigned in join order: O, X, W, Z. The host starts the game once at least 2 players are seated.</p>
          <table className="help-table">
            <thead>
              <tr>
                <th>Mode</th>
                <th>2 players</th>
                <th>3 players</th>
                <th>4 players</th>
              </tr>
            </thead>
            <tbody>
              <tr>
                <td>Simple</td>
                <td>3 in a row</td>
                <td>—</td>
                <td>—</td>
              </tr>
              <tr>
                <td>Complex</td>
                <td>5 in a row</td>
                <td>4 in a row</td>
                <td>3 in a row</td>
              </tr>
              <tr>
                <td>SComplex</td>
                <td>5 in a row</td>
                <td>4 in a row</td>
                <td>3 in a row</td>
              </tr>
            </tbody>
          </table>
          <p className="muted small">Online mode needs the server started with `serve xo --online`. Rooms are in-memory and guests are identified by a browser cookie.</p>
        </section>

        <section className="panel help-card">
          <h2>Sound cues</h2>
          <ul>
            <li><strong>fill.wav</strong> — plays whenever a mark (O, X, W or Z) is placed on the board.</li>
            <li><strong>win.wav</strong> — plays when a game ends with a winner. In offline PvP it is always played at game end, whichever player won.</li>
            <li><strong>lose.wav</strong> — plays when you lose (Player vs Bot or Online). In offline PvP lose.wav is never played at game end.</li>
            <li>Draws are silent. Volume sliders live in Settings XO.</li>
          </ul>
        </section>

        <section className="panel help-card">
          <h2>Bots &amp; controls</h2>
          <p>Player vs Bot works on all three boards. Easy plays loosely (random/greedy 1-ply); Medium searches 2 plies and blocks/takes wins; Hard solves Simple XO exactly and uses depth-5 iterative-deepening alpha-beta on Complex/SComplex. Bot vs Bot pits the same engine against itself on any board.</p>
          <ul>
            <li>Click or tap a cell to place your mark.</li>
            <li>Undo removes the last move (in Player vs Bot it also removes the bot reply).</li>
            <li>Rematch resets the same mode; Resign ends the game in favour of the opponent.</li>
            <li>Esc / Back returns to the menu; the game stays on the server until a new one starts.</li>
          </ul>
        </section>
      </div>
    </div>
  )
}
