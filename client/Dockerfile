# Create a Docker image for the Next.js client application

FROM node:25-alpine

WORKDIR /app

COPY package*.json ./

# Install dependencies after copying package files
RUN npm install

COPY . .

EXPOSE 3000

CMD ["npm", "run", "dev"]