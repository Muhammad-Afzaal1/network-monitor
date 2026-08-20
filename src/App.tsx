import { useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import "./App.css";
import "./Dashboard";
import Dashboard from "./Dashboard";
function App() {
  return (
    <main className="container">
      <h1>Welcome to Network Monitor</h1>

      <div className="row">
        <a href="https://afzaal.online/" target="_blank">
          <img src="/logo.svg" className="logo app" alt="Network Monitor Logo" />
        </a>
      </div>
      <p>Click on the logo to learn more about us or connect with us.</p>

      <Dashboard/>
    </main>
  );
}

export default App;
