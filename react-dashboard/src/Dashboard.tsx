import React, { useEffect, useState } from "react";

interface ServiceStatus {
  rustPort?: string;
  javaPort?: string;
  rustStatus: string;
  javaStatus: string;
  timestamp?: string;
}

const Dashboard: React.FC = () => {
  const [status, setStatus] = useState<ServiceStatus>({
    rustStatus: "Checking...",
    javaStatus: "Checking...",
  });
  const [connected, setConnected] = useState(false);

  // Helper to try multiple possible URLs
  const tryPorts = async (urls: string[]): Promise<string | null> => {
    for (const url of urls) {
      try {
        const res = await fetch(url);
        if (res.ok) {
          const text = (await res.text()).trim();
          if (text && !text.includes("<!DOCTYPE")) return text;
        }
      } catch {
        continue;
      }
    }
    return null;
  };

  const fetchPorts = async () => {
  const rustPort = await tryPorts([
    "http://localhost:63019/active_port",
    "http://localhost:61970/active_port",
  ]) || "unknown";

  const javaPort = await tryPorts([
    "http://localhost:63023/java_active_port",
    "http://localhost:62644/java_active_port",
  ]) || "unknown";

  const rustActive = rustPort !== "unknown";
  const javaActive = javaPort !== "unknown";

  setStatus({
    rustPort,
    javaPort,
    rustStatus: rustActive ? "Active" : "Inactive",
    javaStatus: javaActive ? "Active" : "Inactive",
    timestamp: new Date().toLocaleTimeString(),
  });

  setConnected(rustActive || javaActive);
};

  useEffect(() => {
    fetchPorts();
    const interval = setInterval(fetchPorts, 10000); // refresh every 10s
    return () => clearInterval(interval);
  }, []);

  return (
    <div className="min-h-screen flex flex-col items-center justify-center bg-gradient-to-br from-gray-900 via-slate-800 to-gray-900 text-gray-100 font-sans p-8">
      <div className="w-full max-w-3xl bg-gray-800 rounded-2xl shadow-2xl p-10 border border-gray-700">
        <h1 className="text-4xl font-bold text-center mb-2">
          CerebraLake Dashboard
        </h1>
        <p className="text-center text-gray-400 mb-8">
          Live System Metrics
        </p>

        <div className="flex flex-col space-y-6">
          <div className="text-center">
            <p className="text-lg font-semibold">
              Status:{" "}
              {connected ? (
                <span className="text-green-400">Connected</span>
              ) : (
                <span className="text-red-400">
                  Failed to connect to backend services.
                </span>
              )}
            </p>
          </div>

          <div className="bg-gray-900 rounded-xl p-6 shadow-inner border border-gray-700">
            <h2 className="text-2xl font-semibold mb-2 flex items-center gap-2">
               Rust Service
            </h2>
            <p className="text-gray-300">Port: {status.rustPort}</p>
            <p className="text-gray-300">Status: {status.rustStatus}</p>
          </div>

          <div className="bg-gray-900 rounded-xl p-6 shadow-inner border border-gray-700">
            <h2 className="text-2xl font-semibold mb-2 flex items-center gap-2">
              Control Plane
            </h2>
            <p className="text-gray-300">Port: {status.javaPort}</p>
            <p className="text-gray-300">Status: {status.javaStatus}</p>
          </div>

          <div className="text-center text-gray-500 text-sm">
            Last updated: {status.timestamp || "Fetching..."}
          </div>
        </div>
      </div>

      <footer className="mt-20 text-center text-gray-500 text-sm">
        © 2025 <span className="text-blue-400 font-semibold">CerebraLake</span> |
        Made by JitterX
      </footer>
    </div>
  );
};

export default Dashboard;
