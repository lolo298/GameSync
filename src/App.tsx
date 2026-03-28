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

  async function init() {
    const g = (await invoke("get_installed_games")) as Game[];
    console.log(g);
    setGames(g);
  }

  useEffect(() => {
    if (!appLoaded) {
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
      <div>
        {games.map((game) => (
          <div key={game.id}>
            <h2>{game.name}</h2>
            <p>Path: {game.path}</p>
            <p>Install Type: {game.install_type}</p>
          </div>
        ))}
      </div>
    </main>
  );
}

export default App;
