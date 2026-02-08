'use client';

import { useState, useEffect } from 'react';
import { motion } from 'motion/react';

export default function SpaceParticles() {
  const [particles, setParticles] = useState([]);

  useEffect(() => {
    // generer des particules aléatoires
    const newParticles = Array.from({ length: 100 }, (_, i) => ({
      id: i,
      x: Math.random() * 100,
      y: Math.random() * 100,
      size: Math.random() * 2 + 0.5, // Taille entre 0.5 et 2.5px
      opacity: Math.random() * 0.6 + 0.2, // Opacité entre 0.2 et 0.8
      duration: Math.random() * 3 + 2, // Durée d'animation entre 2 et 5 secondes
      delay: Math.random() * 2, // Délai aléatoire
      type: Math.random() > 0.7 ? 'dust' : 'star', // 30% poussières, 70% étoiles
    }));
    setParticles(newParticles);
  }, []);

  return (
    <div className="absolute inset-0 pointer-events-none overflow-hidden">
      {particles.map((particle) => (
        <motion.div
          key={particle.id}
          className={`absolute rounded-full ${
            particle.type === 'star' 
              ? 'bg-white shadow-[0_0_4px_rgba(255,255,255,0.8)]' 
              : 'bg-cyan-400/40'
          }`}
          style={{
            left: `${particle.x}%`,
            top: `${particle.y}%`,
            width: particle.size,
            height: particle.size,
          }}
          animate={{
            opacity: [particle.opacity, particle.opacity * 0.3, particle.opacity],
            scale: particle.type === 'star' ? [1, 1.3, 1] : [1, 0.8, 1],
          }}
          transition={{
            duration: particle.duration,
            repeat: Infinity,
            delay: particle.delay,
            ease: 'easeInOut',
          }}
        />
      ))}
      
      {/* Poussières flottantes plus grandes (quelques-unes) */}
      {Array.from({ length: 15 }, (_, i) => {
        const startX = Math.random() * 100;
        const startY = Math.random() * 100;
        const endX = startX + (Math.random() * 20 - 10);
        const endY = startY + (Math.random() * 20 - 10);
        const duration = Math.random() * 10 + 15;
        
        return (
          <motion.div
            key={`dust-${i}`}
            className="absolute w-1 h-1 bg-cyan-300/20 rounded-full blur-[1px]"
            style={{
              left: `${startX}%`,
              top: `${startY}%`,
            }}
            animate={{
              x: [`0%`, `${endX - startX}%`, `0%`],
              y: [`0%`, `${endY - startY}%`, `0%`],
              opacity: [0.2, 0.5, 0.2],
            }}
            transition={{
              duration,
              repeat: Infinity,
              ease: 'linear',
            }}
          />
        );
      })}
    </div>
  );
}