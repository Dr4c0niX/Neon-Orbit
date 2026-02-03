import "./globals.css";
import Hyperspeed from "@/components/Hyperspeed";
import { AuthProvider } from "@/context/AuthContext";

export const metadata = {
  title: "Neon Orbit",
  description: "Un espace numérique conçu pour rester en orbite avec votre communauté et vos amis.",
};

export default function RootLayout({ children }) {
  return (
    <html lang="fr-FR">
      <body className="antialiased bg-black text-white">
        <AuthProvider>
          <div className="fixed inset-0 z-0">
            <Hyperspeed />
          </div>
          <div className="relative z-10 w-screen h-screen">
            {children}
          </div>
        </AuthProvider>
      </body>
    </html>
  );
}
