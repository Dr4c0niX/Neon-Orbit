'use client';

import { useState, useMemo } from 'react';
import SpaceParticles from './SpaceParticles';
import SunCore from './SunCore';
import OrbitRing from './OrbitRing';

export default function SolarSystem({ servers }) {
  const [activeServerId, setActiveServerId] = useState(servers[0]?.id || null);
  const activeServer = servers.find(s => s.id === activeServerId) || servers[0];

  // répaartir les planètes sur chaque orbite
  const orbitData = useMemo(() => {
    const orbits = [];
    let remainingServers = [...servers];
    
    const orbitConfigs = [
      { radius: 120, capacity: 4, duration: 60 },
      { radius: 200, capacity: 8, duration: 90 },
      { radius: 280, capacity: 12, duration: 120 },
    ];

    orbitConfigs.forEach((config, i) => {
      if (remainingServers.length === 0) return;
      
      const count = Math.min(remainingServers.length, config.capacity);
      const currentOrbitServers = remainingServers.slice(0, count);
      remainingServers = remainingServers.slice(count);

      orbits.push({
        ...config,
        servers: currentOrbitServers.map((server, index) => ({
          ...server,
          angle: (index / count) * 360,
        }))
      });
    });

    return orbits;
  }, [servers]);

  return (
    <div className="relative w-full h-full flex items-center justify-center overflow-hidden bg-[radial-gradient(ellipse_at_center,_var(--tw-gradient-stops))] from-slate-900/50 via-black to-black">
      <SpaceParticles />
      
      <div className="absolute z-20 flex flex-col items-center justify-center">
        <SunCore activeServer={activeServer} />
      </div>

      <div className="absolute inset-0 flex items-center justify-center">
        {orbitData.map((orbit, orbitIndex) => (
          <OrbitRing 
            key={orbitIndex} 
            orbit={orbit} 
            orbitDuration={orbit.duration}
            activeServerId={activeServerId} 
            onSelect={setActiveServerId} 
          />
        ))}
      </div>
    </div>
  );
}