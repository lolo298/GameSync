import { useEffect, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import "./App.css";

type Game = {
  id: number;
  name: string;
  path: string;
  install_type: "steam" | "epic" | "gog" | "other";
};

function App() {
  const [appLoaded, setAppLoaded] = useState(false);
  const [games, setGames] = useState<Game[]>([]);
  const [query, setQuery] = useState("");
  const [initRunning, setInitRunning] = useState(false);

  async function init() {
    setInitRunning(true);
    const g = (await invoke("get_installed_games")) as Game[];
    console.log(g);
    setGames(g);
    setInitRunning(false);
  }

  useEffect(() => {
    if (!appLoaded && !initRunning) {
      init();
      setAppLoaded(true);
    }
  }, [appLoaded]);

  async function resetApp() {
    await invoke("reset");
    setAppLoaded(false);
  }

  return (
    <main className="container">
      <h1>Welcome to Tauri + React</h1>
      <button onClick={() => resetApp()}>Reset app state</button>
      <input type="text" value={query} onChange={(e) => setQuery(e.target.value)} />
      <div>
        {games.
        filter((game) => game.name.toLowerCase().includes(query.toLowerCase()))
        .map((game) => (
          <Game key={game.id} game={game} />
        ))}
      </div>
    </main>
  );
}

function Game({game}: {game: Game}) {
  const [savePath, setSavePath] = useState<string | null>(null);

  useEffect(() => {
    async function fetchSavePath() {
      const path = await invoke("get_game_saves", { game });
      setSavePath(path as string);
    }
    fetchSavePath();
  }, [game]);

  return (
    <div>
      <h2>{game.name}</h2>
      <p>Path: {game.path}</p>
      <p>Install Type: {game.install_type}</p>
      <p>Save Path: {savePath || "Loading..."}</p>
    </div>
  );
}

export default App;
