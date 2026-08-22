import { useEffect, useState } from "react";
import "./App.css";
import Dashboard from "./Dashboard";
import UpdateBanner from "./UpdateBanner";

type Theme = "light" | "dark";

function getInitialTheme(): Theme {
  const attr = document.documentElement.getAttribute("data-theme");
  if (attr === "light" || attr === "dark") return attr;
  return window.matchMedia("(prefers-color-scheme: dark)").matches
    ? "dark"
    : "light";
}

function App() {
  const [theme, setTheme] = useState<Theme>(getInitialTheme);
  const [isTopVisible, setIsTopVisible] = useState<boolean>(true);

  useEffect(() => {
    document.documentElement.setAttribute("data-theme", theme);
    localStorage.setItem("theme", theme);
  }, [theme]);

  useEffect(() => {
    const handleScroll = (): void => {
      const currentScroll = window.scrollY;
      setIsTopVisible(currentScroll < 20);
    };

    handleScroll();
    window.addEventListener('scroll', handleScroll, { passive: true });
    
    return () => {
      window.removeEventListener('scroll', handleScroll);
    };
  }, []);

  const toggleTheme = () =>
    setTheme((t) => (t === "dark" ? "light" : "dark"));

  return (
    <>
      <button
        className="theme-toggle"
        onClick={toggleTheme}
        aria-label={theme === "dark" ? "Switch to light theme" : "Switch to dark theme"}
        title={theme === "dark" ? "Switch to light theme" : "Switch to dark theme"}
      >
        {theme === "dark" ? <MoonIcon /> : <SunIcon />}
      </button>
      
      <main className="container">
        <div className={`top-wrapper ${!isTopVisible ? 'hidden' : ''}`}>
          <div className="top">
            <h1>Welcome to Network Monitor</h1>
            <div className="row">
              <a href="https://afzaal.online/" target="_blank">
                <img src="/logo3.png" className="logo app" alt="Network Monitor Logo" />
              </a>
            </div>
            <p>Click on the logo to learn more about us or connect with us.</p>
          </div>
        </div>
        
        <div className={`dashboard-wrapper ${!isTopVisible ? 'expanded' : ''}`}>
          <Dashboard />
        </div>
      </main>

      <UpdateBanner />
    </>
  );
}

function SunIcon() {
  return (
    <svg
      viewBox="0 0 24 24"
      fill="none"
      stroke="currentColor"
      strokeWidth="2"
      strokeLinecap="round"
      strokeLinejoin="round"
      aria-hidden="true"
    >
      <circle cx="12" cy="12" r="4" />
      <path d="M12 2v2M12 20v2M4.93 4.93l1.41 1.41M17.66 17.66l1.41 1.41M2 12h2M20 12h2M4.93 19.07l1.41-1.41M17.66 6.34l1.41-1.41" />
    </svg>
  );
}

function MoonIcon() {
  return (
    <svg
      viewBox="0 0 24 24"
      fill="none"
      stroke="currentColor"
      strokeWidth="2"
      strokeLinecap="round"
      strokeLinejoin="round"
      aria-hidden="true"
    >
      <path d="M21 12.79A9 9 0 1 1 11.21 3 7 7 0 0 0 21 12.79z" />
    </svg>
  );
}

export default App;