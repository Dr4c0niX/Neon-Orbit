import "./globals.css";

export const metadata = {
  title: "Neon Orbit",
  description: "Un espace numérique conçu pour rester en orbite avec votre communauté et vos amis. Créez vos serveurs, personnalisez les et discutez !",
};

export default function RootLayout({ children }) {
  return (
    <html lang="fr-FR">
      <body
        className={`antialiased`}
      >
        {children}
      </body>
    </html>
  );
}
