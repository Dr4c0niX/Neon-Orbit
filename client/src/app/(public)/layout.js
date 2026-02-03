import Hyperspeed from "@/components/Hyperspeed";

export default function PublicLayout({ children }) {
  return (
    <>
      <div className="fixed inset-0 z-0">
        <Hyperspeed />
      </div>
      <div className="relative z-10 w-full h-full">
        {children}
      </div>
    </>
  );
}