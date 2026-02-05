export const getImageUrl = (path) => {
    // Retourner l'image depuis MinIO si le chemin commence par /chat-assets
    if (path.startsWith('/chat-assets')) {
        return `${process.env.NEXT_PUBLIC_MINIO_URL}${path}`;
    }

    return path;
};