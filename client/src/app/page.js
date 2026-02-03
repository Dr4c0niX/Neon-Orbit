'use client';

import { motion } from "motion/react";
import Link from "next/link";
import Button from "@/components/Button";
import { useAuth } from "@/context/AuthContext";

export default function Home() {
  const { user } = useAuth();

  return (
    <main className="w-full h-full relative overflow-hidden">
      <motion.nav
        className="hidden sm:flex absolute top-0 w-full justify-between items-center px-10 py-6 z-20"
        initial={{ y: -100, opacity: 0 }}
        animate={{ y: 0, opacity: 1 }}
        transition={{ duration: 0.8, delay: 0.2 }}
      >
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
        <motion.button
          className="px-6 py-2 bg-white text-black font-bold rounded-full hover:bg-cyan-400 transition-all transform hover:scale-105"
          initial={{ scale: 0 }}
          animate={{ scale: 1 }}
          transition={{ duration: 0.5, delay: 0.5 }}
        >
          <Link href={user ? "/home" : "/login"}>
            Open Orbit
          </Link>
        </motion.button>
      </motion.nav>

      <div className="absolute inset-0 flex flex-col justify-center items-center z-10 px-4">
        <div className="text-center max-w-4xl">
          <motion.h1
            className="text-8xl md:text-9xl mb-4 select-none"
            style={{
              fontFamily: "'Square Game', sans-serif",
              backgroundImage: "linear-gradient(90deg, #ff00ff, #00ffff, #9d00ff)",
              backgroundClip: "text",
              WebkitBackgroundClip: "text",
              WebkitTextFillColor: "transparent",
              filter: "drop-shadow(0 0 15px rgba(0, 255, 255, 0.4))",
            }}
            initial={{ opacity: 0, y: 50 }}
            animate={{ opacity: 1, y: 0 }}
            transition={{ duration: 1, delay: 0.3 }}
          >
            Neon Orbit
          </motion.h1>

          <motion.p
            className="text-lg md:text-xl mb-10 opacity-70 tracking-wide max-w-2xl mx-auto"
            initial={{ opacity: 0 }}
            animate={{ opacity: 1 }}
            transition={{ duration: 0.8, delay: 0.6 }}
          >
            Un espace numérique conçu pour rester en orbite avec votre communauté et vos amis. Créez vos serveurs, personnalisez les et discutez !
          </motion.p>

          <motion.div
            className="flex flex-col sm:flex-row gap-4 justify-center items-center"
            initial={{ opacity: 0, y: 30 }}
            animate={{ opacity: 1, y: 0 }}
            transition={{ duration: 0.8, delay: 0.8 }}
          >
            <Link href="/login" className="w-full sm:w-64">
              <Button variant="primary">
                Se connecter
              </Button>
            </Link>
            
            <Link href="/register" className="w-full sm:w-64">
              <Button variant="secondary">
                S'inscrire
              </Button>
            </Link>
          </motion.div>
        </div>
      </div>

      <motion.div
        className="hidden sm:flex absolute bottom-6 w-full px-10 justify-between items-center z-20 opacity-40 text-[10px] uppercase tracking-[0.3em]"
        initial={{ opacity: 0 }}
        animate={{ opacity: 1 }}
        transition={{ duration: 0.5, delay: 1 }}
      >
        <div>System Status: <span className="text-cyan-400 animate-pulse">Online</span></div>
        <div>v1.0 // Built for the future</div>
      </motion.div>
    </main>
  );
}