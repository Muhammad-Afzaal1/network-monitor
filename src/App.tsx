import { useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import "./App.css";
import "./Dashboard";
import Dashboard from "./Dashboard";
function App() {
  const [greetMsg, setGreetMsg] = useState("");
  const [name, setName] = useState("");
  const [message, setMessage] = useState("");

  async function greet() {
    // Learn more about Tauri commands at https://tauri.app/develop/calling-rust/
    setGreetMsg(await invoke("greet", { name }));
    setMessage(await invoke("my_custom_command"));
  }


  return (
    <main className="container">
      <h1>Welcome to Network Monitor</h1>

      <div className="row">
        <a href="https://afzaal.online/" target="_blank">
          <img src="/logo.svg" className="logo app" alt="Network Monitor Logo" />
        </a>
      </div>
      <p>Click on the logo to learn more about us or connect with us.</p>

      <form
        className="row"
        onSubmit={(e) => {
          e.preventDefault();
          greet();
        }}
      >
        <input
          id="greet-input"
          onChange={(e) => setName(e.currentTarget.value)}
          placeholder="Enter a name..."
        />
        <button type="submit">Greet</button>
      </form>
      <p>{greetMsg}</p>
      <p>{message}</p>

      <Dashboard/>
    </main>
  );
}

export default App;
