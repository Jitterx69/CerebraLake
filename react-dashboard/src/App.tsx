import React from "react";
import Dashboard from "./Dashboard";

export default function App() {
  return (
    <div className="min-h-screen bg-gray-950 text-gray-200 flex flex-col items-center p-10">
      <h1 className="text-4xl font-bold text-emerald-400 mb-8">
      </h1>
      <Dashboard />
      <footer className="mt-8 text-sm text-gray-500">
      </footer>
    </div>
  );
}
