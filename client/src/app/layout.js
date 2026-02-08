import "./globals.css";
import { AuthProvider } from "@/context/AuthContext";
import { WebSocketProvider } from "@/context/WebSocketContext";

export const metadata = {
  title: "Neon Orbit",
  description: "Un espace numérique conçu pour rester en orbite avec votre communauté et vos amis.",
};

export default function RootLayout({ children }) {
  return (
    <html lang="fr-FR">
      <body className="antialiased bg-black text-white">
        <AuthProvider>
          <WebSocketProvider>
            <div className="w-screen h-screen">
              {children}
            </div>
          </WebSocketProvider>
        </AuthProvider>
      </body>
    </html>
  );
}
