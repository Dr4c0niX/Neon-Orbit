import Hyperspeed from "@/components/Hyperspeed";

export default function Home() {
  return (
    <main className="fixed inset-0 w-screen h-screen overflow-hidden">
      <Hyperspeed />

      <nav className="hidden sm:flex absolute top-0 w-full justify-between items-center px-10 py-6 z-20">
        <div className="flex items-center gap-3">
          <div 
            className="w-10 h-10 bg-gradient-to-r from-fuchsia-500 via-cyan-500 to-indigo-500"
            style={{
              maskImage: "url('/logo.png')",
              WebkitMaskImage: "url('/logo.png')",
              maskSize: "contain",
              WebkitMaskSize: "contain",
              maskRepeat: "no-repeat",
              WebkitMaskRepeat: "no-repeat",
              filter: "drop-shadow(0 0 8px rgba(0, 255, 255, 0.5))"
            }}
          />
          <div className="text-xl font-bold tracking-tighter" style={{ fontFamily: "'Square Game', sans-serif" }}>
            ORBIT
          </div>
        </div>
        <button className="px-6 py-2 bg-white text-black font-bold rounded-full hover:bg-cyan-400 transition-all transform hover:scale-105">
          Open Orbit
        </button>
      </nav>

      <div className="absolute inset-0 flex flex-col justify-center items-center z-10 px-4">
        <div className="text-center max-w-4xl">
          <h1
            className="text-8xl md:text-9xl mb-4 select-none"
            style={{
              fontFamily: "'Square Game', sans-serif",
              backgroundImage: "linear-gradient(90deg, #ff00ff, #00ffff, #9d00ff)",
              backgroundClip: "text",
              WebkitBackgroundClip: "text",
              WebkitTextFillColor: "transparent",
              filter: "drop-shadow(0 0 15px rgba(0, 255, 255, 0.4))",
            }}
          >
            Neon Orbit
          </h1>

          <p className="text-lg md:text-xl mb-10 opacity-70 tracking-wide max-w-2xl mx-auto">Un espace numérique conçu pour rester en orbite avec votre communauté et vos amis. Créez vos **serveurs**, personnalisez les et discutez !</p>

          <div className="flex flex-col sm:flex-row gap-4 justify-center items-center">
            <button className="group relative w-full sm:w-64 px-8 py-4 bg-cyan-500/10 border border-cyan-500/50 rounded-lg overflow-hidden transition-all hover:bg-cyan-500/20">
              <span className="relative z-10 font-bold tracking-widest uppercase">Se connecter</span>
              <div className="absolute inset-0 bg-cyan-500 mix-blend-overlay opacity-0 group-hover:opacity-20 transition-opacity"></div>
            </button>
            
            <button className="group relative w-full sm:w-64 px-8 py-4 bg-white/5 border border-white/10 backdrop-blur-md rounded-lg overflow-hidden transition-all hover:bg-white/10">
              <span className="relative z-10 font-bold tracking-widest uppercase">S'inscrire</span>
              <div className="absolute inset-0 bg-white mix-blend-overlay opacity-0 group-hover:opacity-10 transition-opacity"></div>
            </button>
          </div>
        </div>
      </div>

      <div className="hidden sm:flex absolute bottom-6 w-full px-10 justify-between items-center z-20 opacity-40 text-[10px] uppercase tracking-[0.3em]">
        <div>System Status: <span className="text-cyan-400 animate-pulse">Online</span></div>
        <div>v1.0 // Built for the future</div>
      </div>
    </main>
  );
}